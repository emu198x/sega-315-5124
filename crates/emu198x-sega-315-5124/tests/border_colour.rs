//! The border shows the colour R7 selects as the beam crosses it.

use emu198x_sega_315_5124::{DOTS_PER_LINE, SegaVdp, VdpRegion, VdpVariant};

const RED: u32 = 0xFFFF_0000;
const GREEN: u32 = 0xFF00_FF00;
const BLACK: u32 = 0xFF00_0000;

fn write_register(vdp: &mut SegaVdp, register: u8, value: u8) {
    vdp.write_control(value);
    vdp.write_control(0x80 | register);
}

/// Mode 4 with the display on: a black picture, and a border that is red when
/// R7 is 0 and green when it is 1.
fn vdp(region: VdpRegion) -> SegaVdp {
    let mut vdp = SegaVdp::new(region, VdpVariant::Sms2);
    write_register(&mut vdp, 0, 0x04);
    write_register(&mut vdp, 1, 0x40);
    for (entry, colour) in [(16, 0x03), (17, 0x0C)] {
        vdp.write_control(entry);
        vdp.write_control(0xC0);
        vdp.write_data(colour);
        for _ in 0..DOTS_PER_LINE {
            vdp.tick();
        }
    }
    finish_frame(&mut vdp);
    finish_frame(&mut vdp);
    vdp
}

fn finish_frame(vdp: &mut SegaVdp) {
    while !vdp.tick() {}
}

fn run_to(vdp: &mut SegaVdp, line: u16, dot: u16) {
    while (vdp.scanline(), vdp.dot()) != (line, dot) {
        vdp.tick();
    }
}

/// Every pixel of the frame, checked against a rule for the border.
fn assert_border(vdp: &SegaVdp, region: VdpRegion, colour: impl Fn(u32, u32) -> u32) {
    let (left, top) = (region.border_left(), region.border_top(192));
    for y in 0..region.framebuffer_height() {
        for x in 0..region.framebuffer_width() {
            let picture = (left..left + 256).contains(&x) && (top..top + 192).contains(&y);
            let expected = if picture { BLACK } else { colour(x, y) };
            assert_eq!(
                vdp.framebuffer_pixel(x, y),
                Some(expected),
                "{region:?} ({x}, {y})"
            );
        }
    }
}

/// A change during the picture shows from the next border pixel scanned: that
/// line's right side, and both sides of every line below it.
#[test]
fn a_change_part_way_down_shows_from_that_line() {
    for region in [VdpRegion::Ntsc, VdpRegion::Pal] {
        let mut vdp = vdp(region);
        run_to(&mut vdp, 100, 128);
        write_register(&mut vdp, 7, 1);
        finish_frame(&mut vdp);
        let line = region.border_top(192) + 100;
        assert_border(&vdp, region, |x, y| {
            if y > line || (y == line && x >= 128) {
                GREEN
            } else {
                RED
            }
        });
    }
}

/// The top border is scanned before its frame begins. A change after the last
/// visible line belongs to the next frame, and the finished one is untouched.
#[test]
fn a_change_above_the_picture_belongs_to_the_next_frame() {
    for region in [VdpRegion::Ntsc, VdpRegion::Pal] {
        let mut vdp = vdp(region);
        let top = region.border_top(192);
        let line = vdp.lines_per_frame() - top as u16 + 10;
        run_to(&mut vdp, line, 0);
        write_register(&mut vdp, 7, 1);
        finish_frame(&mut vdp);
        assert_border(&vdp, region, |_, _| RED);

        // The left border of row 10 was scanned at the end of the line before.
        let left = region.border_left();
        finish_frame(&mut vdp);
        assert_border(&vdp, region, |x, y| {
            if y > 10 || (y == 10 && x >= left) {
                GREEN
            } else {
                RED
            }
        });
    }
}

/// Drawing a line at a time puts a change on the same lines.
#[test]
fn whole_lines_agree_with_single_dots() {
    let region = VdpRegion::Ntsc;
    let mut dots = vdp(region);
    let mut lines = vdp(region);
    run_to(&mut dots, 100, 0);
    while lines.scanline() != 100 {
        lines.tick_scanline();
    }
    for vdp in [&mut dots, &mut lines] {
        write_register(vdp, 7, 1);
    }
    for _ in 0..2 {
        finish_frame(&mut dots);
        while !lines.tick_scanline() {}
        assert!(dots.framebuffer() == lines.framebuffer());
    }
}

/// The displayed pixels are all a host sees, wherever the beam is.
#[test]
fn the_framebuffer_never_changes_size() {
    let region = VdpRegion::Ntsc;
    let mut vdp = vdp(region);
    let size = (region.framebuffer_width() * region.framebuffer_height()) as usize;
    for _ in 0..vdp.lines_per_frame() {
        assert_eq!(vdp.framebuffer().len(), size);
        vdp.tick_scanline();
    }
}
