//! `run` draws a stretch of dots at once. These race it against stepping one
//! dot at a time, with random video memory and registers that keep changing
//! part-way along a line.

use emu198x_sega_315_5124::{SegaVdp, VdpRegion, VdpVariant};

/// A small generator, so each seed always does the same thing.
struct Random(u32);

impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    fn below(&mut self, limit: u32) -> u32 {
        (self.next() >> 7) % limit
    }

    fn byte(&mut self) -> u8 {
        self.below(256) as u8
    }
}

fn set_register(vdp: &mut SegaVdp, register: u8, value: u8) {
    vdp.read_status();
    vdp.write_control(value);
    vdp.write_control(0x80 | register);
}

/// A register value that usually leaves Mode 4 and the display on.
fn register_value(random: &mut Random, register: u8) -> u8 {
    let value = random.byte();
    match register {
        0 if random.below(16) != 0 => value | 0x04,
        1 if random.below(16) != 0 => value | 0x40,
        _ => value,
    }
}

/// The saved state with what it leaves out, and the picture.
fn everything(vdp: &SegaVdp) -> (Vec<u8>, &[u32]) {
    let mut state = Vec::new();
    vdp.save_state(&mut state);
    state.extend(vdp.scanline().to_le_bytes());
    state.extend(vdp.dot().to_le_bytes());
    state.push(u8::from(vdp.interrupt));
    state.extend(vdp.cpu_access_overruns().to_le_bytes());
    (state, vdp.framebuffer())
}

fn race(name: &str, create: impl Fn() -> SegaVdp) {
    for seed in 1..=12 {
        let mut random = Random(0x9E37_79B9_u32.wrapping_mul(seed) | 1);
        let mut run = create();
        let mut stepped = create();
        for address in 0..0x4000 {
            let value = random.byte();
            run.write_vram(address, value);
            stepped.write_vram(address, value);
        }
        for register in 0..11 {
            let value = register_value(&mut random, register);
            set_register(&mut run, register, value);
            set_register(&mut stepped, register, value);
        }
        let mut frames = 0;
        let mut interrupts = 0;
        while frames < 6 {
            let action = random.below(8);
            let value = random.byte();
            let register = random.below(11) as u8;
            let setting = register_value(&mut random, register);
            for vdp in [&mut run, &mut stepped] {
                match action {
                    0 | 1 => set_register(vdp, register, setting),
                    2 => vdp.write_data(value),
                    3 => {
                        vdp.read_data();
                    }
                    4 => {
                        // Point at colour memory, then write a colour.
                        vdp.read_status();
                        vdp.write_control(value & 0x3F);
                        vdp.write_control(0xC0);
                        vdp.write_data(value ^ setting);
                    }
                    5 => vdp.latch_h_counter(),
                    _ => {}
                }
            }
            let dots = match random.below(4) {
                0 => random.below(12),
                1 => random.below(342 * 6),
                _ => random.below(342),
            };
            let ended = run.run(dots);
            let expected = (0..dots).fold(false, |ended, _| stepped.tick() | ended);
            assert_eq!(ended, expected, "{name} {seed}: the end of a frame");
            assert!(
                everything(&run) == everything(&stepped),
                "{name} {seed}, frame {frames}: the chips differ"
            );
            frames += u32::from(ended);
            interrupts += u32::from(run.interrupt);
        }
        assert!(
            interrupts > 0 || seed != 1,
            "{name} never raised an interrupt"
        );
    }
}

#[test]
fn a_315_5124_runs_the_same_in_stretches_or_in_dots() {
    race("315-5124", || {
        SegaVdp::new(VdpRegion::Ntsc, VdpVariant::Sms1)
    });
}

#[test]
fn a_315_5246_runs_the_same_in_stretches_or_in_dots() {
    race("315-5246", || {
        SegaVdp::new(VdpRegion::Pal, VdpVariant::Sms2)
    });
}

#[test]
fn a_game_gear_runs_the_same_in_stretches_or_in_dots() {
    race("Game Gear", SegaVdp::new_game_gear);
}

/// Bit 1 of a name table entry's high byte mirrors its tile left to right.
#[test]
fn a_flipped_tile_is_drawn_back_to_front() {
    let row = |flip: u8| {
        let mut vdp = SegaVdp::new(VdpRegion::Ntsc, VdpVariant::Sms2);
        set_register(&mut vdp, 0, 0x04);
        set_register(&mut vdp, 1, 0x40);
        set_register(&mut vdp, 2, 0xFF);
        set_register(&mut vdp, 5, 0xFF);
        // No sprites, and tile 1 in the top left-hand corner.
        vdp.write_vram(0x3F00, 0xD0);
        vdp.write_vram(0x3800, 1);
        vdp.write_vram(0x3801, flip);
        vdp.write_vram(32, 0b1101_0000);
        vdp.read_status();
        vdp.write_control(1);
        vdp.write_control(0xC0);
        vdp.write_data(0x3F);
        while !vdp.run(342) {}
        while !vdp.run(342) {}
        let (left, top) = (
            VdpRegion::Ntsc.border_left(),
            VdpRegion::Ntsc.border_top(192),
        );
        (0..8)
            .map(|x| vdp.framebuffer_pixel(left + x, top) != Some(0xFF00_0000))
            .collect::<Vec<_>>()
    };
    let drawn = [true, true, false, true, false, false, false, false];
    let mut mirrored = drawn;
    mirrored.reverse();
    assert_eq!(row(0), drawn);
    assert_eq!(row(2), mirrored);
}
