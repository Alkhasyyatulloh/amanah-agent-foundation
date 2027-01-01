# Vision & Mission / Visi & Misi

> Al Kh, 1 January 2027: *"Membuat evolusi ai agent lebih maju 50 tahun
> kedepan dan nantinya ai agent bisa memperbaiki diri menanam di laptop pc
> user sendiri membuat rencana evolusi revolusioner ai."*
> (Make AI-agent evolution advance 50 years ahead; one day the agent repairs
> itself, embedded in the user's own laptop/PC, following a revolutionary
> AI evolution plan.)

## Vision (English)

AI agents that evolve 50 years ahead of today — agents that **repair and
improve themselves**, live **embedded in each user's own laptop or PC**
(local-first, the user's data belongs to the user), and follow a
**revolutionary, measured evolution plan**: every generation must prove it
is better with tests and evidence, or it rolls back. Mass-produced, fast,
and cheap, so people with little money enjoy this progress too — not only
the rich.

## Mission (English)

1. **Automatic self-evolution first.** The agent scores itself (tests,
   benchmarks, verified claims), proposes an improvement, builds the next
   generation, tests it, and keeps it only if measurably better. Failure
   rolls back. A human keeps publish approval; money and KYC are never
   automatic.
2. **Self-repair.** The agent detects its own faults (stale memory, broken
   steps, failed checks), repairs them inside a sandbox, verifies the
   repair, and writes every step to an audit log the user can read.
3. **Embedded in the user's own laptop/PC.** Local-first install on
   Windows/Linux, works offline, updates generation-by-generation with
   backup + rollback, asks permission before acting, sends no private data
   anywhere, and sips tokens and energy so old hardware stays useful.
4. **Revolutionary evolution plan.** Staged 1/5/10/25/50-year roadmap
   ([roadmap-50-tahun.md](roadmap-50-tahun.md)): from trusted software
   agent, to self-repairing resident agent, to cheap mass-produced robot
   agents with published bills of materials that fall every generation.
5. **For everyone.** Open source, Indonesian and regional languages first,
   used phones/laptops as the reference device, honest cost targets —
   targets, never promises.

## Visi (Bahasa Indonesia)

AI agent yang berevolusi 50 tahun lebih maju dari hari ini — agent yang
**memperbaiki dan meningkatkan dirinya sendiri**, hidup **tertanam di
laptop/PC user sendiri** (local-first, data milik user), dan mengikuti
**rencana evolusi revolusioner yang terukur**: tiap generasi wajib
membuktikan lebih baik dengan test dan bukti, atau rollback. Produksi
massal, cepat, dan murah, agar orang kalangan bawah ikut menikmati —
bukan hanya orang kaya.

## Misi (Bahasa Indonesia)

1. **Evolusi otomatis dulu.** Agent menilai diri (test, benchmark, klaim
   terverifikasi), mengusulkan perbaikan, membangun generasi berikut,
   mengujinya, dan hanya mempertahankannya bila terbukti lebih baik.
   Gagal = rollback. Manusia pegang persetujuan publish; uang dan KYC
   tidak pernah otomatis.
2. **Memperbaiki diri.** Agent mendeteksi kerusakannya sendiri (memori
   basi, langkah gagal, cek rusak), memperbaikinya di sandbox,
   memverifikasi perbaikan, dan menulis tiap langkah ke audit log yang
   bisa dibaca user.
3. **Tertanam di laptop/PC user sendiri.** Install local-first di
   Windows/Linux, jalan offline, update per generasi dengan backup +
   rollback, minta izin sebelum bertindak, tidak mengirim data pribadi ke
   mana pun, hemat token dan energi agar perangkat lama tetap berguna.
4. **Rencana evolusi revolusioner.** Roadmap bertahap 1/5/10/25/50 tahun
   ([roadmap-50-tahun.md](roadmap-50-tahun.md)): dari agent perangkat
   lunak terpercaya, ke agent penghuni yang memperbaiki diri, ke robot
   agent produksi massal murah dengan daftar biaya terbuka yang turun
   tiap generasi.
5. **Untuk semua orang.** Open source, Bahasa Indonesia dan bahasa daerah
   dulu, HP/laptop bekas sebagai perangkat referensi, target biaya jujur —
   target, bukan janji.

## Self-host technical plan / Rencana teknis self-host

| Piece | Plan |
|---|---|
| Installer | One small installer per OS (Windows `.msi`/portable zip, Linux tarball/AppImage), no admin rights, installs into the user's own folder |
| Runtime | Single std-only binary + local data folder; works fully offline; network only when the user allows a sync/update |
| Data | Local-first: memory, board, audit log stay on the device; export/backup is a user action, never silent upload |
| Update | Generation update = download/package locally → backup current generation → run full test suite → measured score must improve → human approves → switch; any failure rolls back to the backup automatically |
| Permission | Tiered sandbox (Read < Write < Publish < Money < Identity); money/KYC never auto-granted; every decision audit-logged |
| Frugality | Device profiles (used phone ≤2,000 tokens/task), saver mode drops optional work never safety checks, offline queue syncs in order |
| Self-repair | Fault checks (stale facts, failed steps, audit integrity) run locally; repairs are proposed, tested in sandbox, verified, logged |

Implemented today in `src/lib.rs` component 9: self-host profile, device
readiness check, and a generation update plan that refuses to apply
without backup + passing tests + human approval — and works offline when
the update package is already local.
