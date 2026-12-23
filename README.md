# sega-315-5124

The Sega 315-5124 video display processor of the Master System, with its
315-5246 and Game Gear relatives, as a Rust crate you can use on its own.

| Crate | Registry |
|---|---|
| [`emu198x-sega-315-5124`](https://github.com/emu198x/sega-315-5124/tree/main/crates/emu198x-sega-315-5124) | [crates.io](https://crates.io/crates/emu198x-sega-315-5124) |

Part of [Emu198x](https://emu198x.github.io/), a family of cycle-accurate
retro-computing emulators. The Sega Master System and Game Gear use it.

## What it models

The VDP extends the TMS9918A with Mode 4. The crate models Mode 4:

- **Background:** 4bpp tiles with per-tile flip, priority and palette
  select, and horizontal and vertical scrolling.
- **Sprites:** eight per line, in the four size and magnification
  combinations, and the sprite overflow flag.
- **Colour:** two 16-colour palettes drawn from 64 colours. The Game Gear
  extends CRAM to 12-bit colour and shows a 160x144 window from the centre
  of the 256x192 active area, with no border.
- **Line interrupts:** the R10 counter, and the status register.
- **Counters:** the V counter, and the H counter latched through the
  controller port's TH line, which is how a light gun reports its position.
  The beam can also be located anywhere on the framebuffer, border included.
- **Display heights:** 192 lines, and the 224 and 240-line modes on the
  315-5246.
- **CPU access to VRAM and CRAM:** a data-port access is held until the VDP
  has a free memory cycle. A program that writes faster than that loses
  bytes, and the crate counts them.
- **Framebuffer:** the window a television shows, for NTSC and PAL.

The chip is stepped one dot at a time by the machine. It owns no bus and
makes no callbacks: the machine reads and drives its pins between ticks. The
state is public through accessors and can be saved and restored.

The crate models the 315-5124 (Sms1) and the 315-5246 (Sms2), and a Game
Gear, which the source says carries a 315-5246. The variants differ in the
address-bus mask bits (only the 315-5124 masks), the extended display heights
(only the 315-5246 has them) and the colour output levels. I have not checked
whether any other revision behaves differently.

## Using it

```rust
use emu198x_sega_315_5124::{SegaVdp, VdpRegion, VdpVariant};

let mut vdp = SegaVdp::new(VdpRegion::Ntsc, VdpVariant::Sms2);
vdp.write_control(0x40); // register 1: display on
vdp.write_control(0x81);
while !vdp.tick() {} // one dot at a time, until the frame ends
let pixels = vdp.framebuffer();
assert_eq!(
    pixels.len() as u32,
    vdp.framebuffer_width() * vdp.framebuffer_height()
);
```

The [API documentation](https://docs.rs/emu198x-sega-315-5124) is on
docs.rs.

## How it is checked

Each row is a test file in
[`tests/`](https://github.com/emu198x/sega-315-5124/tree/main/crates/emu198x-sega-315-5124/tests).
The sources are the ones each file's header names. Genesis Plus GX and MAME
are implementations, not measurements of hardware.

| Area | Checked against |
|---|---|
| Register decode | SMS Power's *Development: VDP Registers* page |
| Address-bus mask bits on the 315-5124 | The same page; Genesis Plus GX's masks agree with it |
| Sprite sizes and magnification | A table from this project's own distillation of the SMS Power register page |
| 224 and 240-line modes | Genesis Plus GX's decode of the mode bits |
| Line-interrupt counter | Genesis Plus GX's frame loop |
| H counter, port $7F | MAME's formula; the test checks the structure it produces |
| Sprite overflow with the display blanked | FluBBa's *SMS VDP Test* 1.31, test 54; MAME and Genesis Plus GX agree |
| CPU access timing | Sega's *Software Reference Manual for the Sega Mark III* (1986), and forum measurements of an SMS2 by Maxim (2007) and sverx (2016) |
| Beam position on the framebuffer | The header names no source |

No test here compares the crate with a recording from a real Master System
or Game Gear.

## Known accuracy bugs

Every Emu198x chip shares one issue tracker, in the
[emulator's repository](https://github.com/emu198x/emu198x/issues?q=is%3Aissue%20is%3Aopen%20label%3Achip%3Asega-315-5124),
where this chip's issues carry the `chip:sega-315-5124` label. This list was
last checked against it on 10 December 2026.

No wrong behaviour is recorded against this chip. The one open issue that
concerns it asks for more checking, and is under Uncertainties.

## Uncertainties

These are places where I don't know that the crate is right.

- **Dot placement and line-interrupt timing in a running program.** I
  still have to qualify VDP dot placement against the Z80, and the
  line-interrupt reload and status, through a running program.
  ([emu198x#2537](https://github.com/emu198x/emu198x/issues/2537), which
  also covers cartridge banking, a machine matter.)
- **Where the CPU access windows fall.** No source gives Mode 4's slot
  positions. The community figure is one every 32 pixels on an active line
  and one every 4 on a blank one, and one source calls it speculation. The
  crate uses windows every 32 dots after a 7-dot delay, which puts the
  boundary at the 26 Z80 cycles measured on an SMS2. The phase of the
  windows within the line is my choice.
- **When a border colour change shows.** The crate draws the border in the
  colour R7 selects as the beam crosses it, so a change shows from the next
  border pixel. No source I found says the chip holds R7 for a line or a
  frame, and none gives the exact dot. Nobody has measured it.
- **What a late access does.** Nobody has measured it. Sources offer two
  answers; the crate follows the Sega-specific evidence, where a late write
  lands at the earlier write's address.
- **Game Gear colour levels.** MAME expands the 12-bit CRAM by replicating
  nibbles and carries a note to measure it. No measurement exists, so the
  crate does the same.

## Not modelled

- **The TMS9918A modes.** With M4 clear, the crate draws the whole active
  area as backdrop in Graphics I, Graphics II, Text and Multicolor. The
  machines built around those modes use `emu198x-ti-tms9918` instead. The
  Master System modes would need their own colours, so reusing that crate's
  pipeline would draw the right shapes in the wrong colours. The only
  exposure is a Master System cartridge that switches to one of them.
- **The 224 and 240-line modes on a Game Gear.** The crate holds a Game Gear
  at 192 lines. That is a decision, not a fact about the silicon: no source
  says where the LCD window would sit on a taller picture, and no Game Gear
  software is known to ask.

## Reporting a difference from real hardware

Open an issue on
[emu198x/emu198x](https://github.com/emu198x/emu198x/issues/new/choose),
whether you use this crate on its own or inside the emulator. This
repository takes pull requests but not issues, so that every report is in
one place and nobody has to know which chip is at fault before filing.

The most useful reports name the console model and VDP revision, include the
program or register sequence, and say what real hardware does and how you
know: a manual page, a recording, or a test from a suite such as SMS VDP
Test.

## Contributing

See the [contributing guide](https://github.com/emu198x/.github/blob/main/CONTRIBUTING.md).
A fix should cite the hardware source it follows and come with a test that
fails without it.

## Releases and licence

The crate is versioned on its own and bumps only when it changes; see the
[changelog](https://github.com/emu198x/sega-315-5124/blob/main/crates/emu198x-sega-315-5124/CHANGELOG.md).
Releases go through release-plz: merging its release pull request tags the
crate and publishes it.

Licensed GPL-2.0-or-later.
