//! Linux hardware ladder probe guard, preserving the original cleanup.

use iced_x86::{
   Decoder,
   DecoderOptions,
   Mnemonic,
   OpKind,
};
use phoenix_hook::image::Format;

use crate::{
   Found,
   index::{
      Index,
      Isa,
   },
   locate::CodePatch,
   one,
};

/// Skips candidate probing through the original empty-list cleanup branch.
pub fn hardware_ladder_probe(ix: &Index<'_>) -> Found<CodePatch> {
   if ix.image.format != Format::Elf
      || !matches!(ix.isa, Isa::X86_64 { win64: false })
   {
      return Err("hardware ladder probe requires Linux x86-64".to_owned());
   }
   let func = ix
      .literal(b"hardware ladder probe: open failed")
      .one("hardware ladder probe")?;
   let code = ix.image
      .read(func.start, func.end - func.start)
      .ok_or_else(|| "hardware ladder probe is unmapped".to_owned())?;
   probe_guard(code, func.start)
}

fn probe_guard(code: &[u8], start: usize) -> Found<CodePatch> {
   let lines = Decoder::with_ip(
      64,
      &code[..code.len().min(512)],
      start as u64,
      DecoderOptions::NONE,
   )
   .into_iter()
   .take(80)
   .collect::<Vec<_>>();
   let mut sites = Vec::new();
   for pair in lines.windows(2) {
      let test = &pair[0];
      let branch = &pair[1];
      if test.mnemonic() != Mnemonic::Test
         || branch.mnemonic() != Mnemonic::Je
         || test.op0_kind() != OpKind::Register
         || test.op1_kind() != OpKind::Register
         || test.op0_register() != test.op1_register()
      {
         continue;
      }
      let Ok(target) = usize::try_from(branch.near_branch_target()) else {
         continue;
      };
      let Some(offset) = target.checked_sub(start) else {
         continue;
      };
      if target as u64 <= branch.next_ip()
         || !(code.len() / 2..code.len()).contains(&offset)
      {
         continue;
      }
      // The target must retain the original None discriminant store, after
      // dropping the candidate list, instead of an allocation failure exit.
      let cleanup = Decoder::with_ip(
         64,
         &code[offset..code.len().min(offset + 128)],
         target as u64,
         DecoderOptions::NONE,
      );
      let has_none = cleanup
         .into_iter()
         .take_while(|line| line.mnemonic() != Mnemonic::Ret)
         .any(|line| {
            line.mnemonic() == Mnemonic::Mov
               && line.op0_kind() == OpKind::Memory
               && line.op1_kind() == OpKind::Immediate8
               && line.immediate8() == 0xff
         });
      let Ok(at) = usize::try_from(test.ip()) else {
         continue;
      };
      let Some(index) = at.checked_sub(start) else {
         continue;
      };
      let Some(bytes) = code.get(index..index + 3) else {
         continue;
      };
      if has_none && matches!(bytes[0], 0x48 | 0x49 | 0x4c | 0x4d) && bytes[1] == 0x85 {
         sites.push(at + 1);
      }
   }
   let site = one("hardware ladder probe guard", &sites)?;
   Ok(CodePatch {
      site,
      len:     1,
      shipped: [0x85, 0, 0, 0],
      patched: [0x31, 0, 0, 0],
   })
}

#[cfg(test)]
mod tests {
   use super::probe_guard;

   fn probe() -> Vec<u8> {
      let mut code = vec![0x90; 160];
      // test rcx, rcx; je +71 to the original cleanup at offset 96.
      code[16..25].copy_from_slice(&[0x48, 0x85, 0xc9, 0x0f, 0x84, 71, 0, 0, 0]);
      // mov byte ptr [r14], 0xff; ret.
      code[104..109].copy_from_slice(&[0x41, 0xc6, 0x06, 0xff, 0xc3]);
      code
   }

   #[test]
   fn patches_only_the_test_opcode_before_original_cleanup() {
      let mut code = probe();
      let patch = probe_guard(&code, 0x1000).expect("probe guard");
      assert_eq!((patch.site, patch.len), (0x1011, 1));
      assert_eq!(patch.shipped[0], 0x85);
      assert_eq!(patch.patched[0], 0x31);
      code[17] = patch.patched[0];
      assert_eq!(&code[104..109], &[0x41, 0xc6, 0x06, 0xff, 0xc3]);
   }

   #[test]
   fn rejects_different_registers() {
      let mut code = probe();
      code[18] = 0xc8;
      assert!(probe_guard(&code, 0x1000).is_err());
   }

   #[test]
   fn rejects_a_branch_without_the_none_cleanup() {
      let mut code = probe();
      code[104..109].fill(0x90);
      assert!(probe_guard(&code, 0x1000).is_err());
   }

   #[test]
   fn rejects_ambiguous_guards() {
      let mut code = probe();
      code[32..41].copy_from_slice(&[0x48, 0x85, 0xd2, 0x0f, 0x84, 55, 0, 0, 0]);
      assert!(probe_guard(&code, 0x1000).is_err());
   }
}
