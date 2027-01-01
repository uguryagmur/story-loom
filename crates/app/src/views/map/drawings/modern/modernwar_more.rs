//! The places of a modern war, from the trenches to the airfield.

use super::modernwar_props::{At, Brush, arc};
use crate::theme::Tone;
use std::f32::consts::{PI, TAU};

/// Coils of barbed wire along the ground.
fn wire(b: &mut Brush, x: f32, y: f32, w: f32, r: f32) {
    let turns = (w / r * 1.15).round();
    let steps = turns as usize * 12;
    let on = |i: usize| {
        let t = i as f32 / steps as f32;
        let a = t * turns * TAU + PI;
        (x + r + t * (w - 2.0 * r) + a.cos() * r, y + r + a.sin() * r)
    };
    let way: Vec<At> = (0..=steps).map(on).collect();
    b.line(&way, 0.75, Tone::Coal);
    for i in (4..steps).step_by(6) {
        let (a, c) = on(i);
        b.line(&[(a - 0.05, c - 0.045), (a + 0.05, c + 0.045)], 0.7, Tone::Ink);
    }
}

/// A trench, cut open, with soldiers in it.
pub fn trench(b: &mut Brush) {
    b.plate(-0.8, 0.2, 1.6, 0.72, Tone::Wood);
    for y in [0.38, 0.56, 0.74] {
        b.line(&[(-0.8, y), (0.8, y)], 0.7, Tone::Ink);
    }
    b.person(-0.38, 0.22, 0.86, Tone::Marsh, Tone::DarkLeaf);
    b.line(&[(-0.14, 0.3), (-0.2, 1.1)], 1.2, Tone::Ink);
    b.plate(0.16, 0.2, 0.62, 0.24, Tone::Earth);
    b.person(0.4, 0.44, 0.84, Tone::Marsh, Tone::DarkLeaf);
    b.bar(&[(0.36, 1.0), (0.66, 1.07)], 0.05, Tone::Wood);
    b.line(&[(0.66, 1.07), (1.06, 1.16)], 1.1, Tone::Ink);
    b.shape(
        &[
            (-1.6, 0.9),
            (-0.82, 0.9),
            (-0.7, 0.24),
            (0.72, 0.24),
            (0.84, 0.86),
            (1.9, 0.82),
            (1.85, 0.25),
            (1.55, 0.0),
            (-1.35, 0.0),
            (-1.65, 0.3),
        ],
        Tone::Earth,
    );
    for (x, y) in [(-1.25, 0.5), (-0.95, 0.24), (1.15, 0.5), (1.5, 0.34), (0.4, 0.1)] {
        b.spot(x, y, 0.09, 0.055, Tone::DarkEarth);
    }
    b.sandbags(-1.52, 0.88, 2, 2, 0.36);
    b.sandbags(0.82, 0.84, 1, 1, 0.36);
    wire(b, 1.2, 0.82, 0.72, 0.17);
}

/// Wire, mines and craters between two fronts.
pub fn no_mans_land(b: &mut Brush) {
    b.ground(0.0, 0.18, 1.5, 0.42, Tone::Earth);
    for (x, y, r) in [(-0.85, 0.2, 0.34), (0.35, -0.04, 0.27)] {
        b.oval(x, y, r, r * 0.34, Tone::Dune);
        b.spot(x, y - 0.015, r * 0.74, r * 0.2, Tone::Coal);
    }
    for x in [-1.2, -0.35, 0.5, 1.25] {
        b.bar(&[(x - 0.17, 0.32), (x + 0.17, 0.9)], 0.06, Tone::Wood);
        b.bar(&[(x + 0.17, 0.32), (x - 0.17, 0.9)], 0.06, Tone::Wood);
    }
    wire(b, -1.3, 0.38, 2.65, 0.24);
    // A mine that shows, and the warning.
    for (x, y) in [(-0.3, -0.05), (0.02, 0.17)] {
        b.shape(&arc((x, y), 0.16, 0.13, 0.0, PI, 10), Tone::Iron);
        b.line(&[(x, y + 0.12), (x, y + 0.2)], 1.3, Tone::Ink);
    }
    b.bar(&[(0.92, -0.12), (0.92, 0.6)], 0.07, Tone::Wood);
    b.shape(&[(0.5, 0.46), (1.34, 0.46), (0.92, 1.2)], Tone::Gold);
    b.spot(0.92, 0.77, 0.13, 0.12, Tone::Ink);
    b.patch(0.855, 0.57, 0.13, 0.12, Tone::Ink);
    for x in [0.87, 0.97] {
        b.spot(x, 0.76, 0.035, 0.035, Tone::Gold);
    }
}

/// A bunker of concrete in a hill.
pub fn bunker(b: &mut Brush) {
    b.soft(
        &[(-1.6, 0.0), (-1.2, 0.62), (-0.5, 1.08), (0.3, 1.14), (1.1, 0.75), (1.6, 0.0), (0.0, -0.04)],
        Tone::Leaf,
    );
    b.soft_flat(&[(0.7, 0.9), (1.12, 0.68), (1.5, 0.05), (0.9, 0.05)], Tone::DarkLeaf);
    b.shape(&[(-1.1, 0.0), (1.1, 0.0), (0.96, 0.72), (-0.96, 0.72)], Tone::Rock);
    b.flat(&[(0.62, 0.02), (1.07, 0.02), (0.94, 0.7), (0.56, 0.7)], Tone::DarkRock);
    b.shape(&[(-1.16, 0.68), (1.16, 0.68), (0.9, 0.92), (-0.9, 0.92)], Tone::Smoke);
    b.patch(-0.72, 0.36, 1.1, 0.2, Tone::Ink);
    b.bar(&[(-0.1, 0.46), (-0.95, 0.52)], 0.09, Tone::Iron);
    b.patch(0.66, 0.0, 0.26, 0.46, Tone::Ink);
    b.sandbags(-1.5, -0.1, 4, 2, 0.34);
    for x in [-0.5, 0.25, 0.6] {
        b.line(&[(x, 1.02), (x - 0.05, 1.24)], 1.0, Tone::DarkLeaf);
        b.line(&[(x + 0.03, 1.02), (x + 0.09, 1.22)], 1.0, Tone::DarkLeaf);
    }
}

/// A machine gun behind sandbags.
pub fn machine_gun(b: &mut Brush) {
    b.ground(0.0, 0.0, 1.45, 0.16, Tone::Dune);
    b.bar(&[(-1.05, 0.3), (-1.05, 1.5)], 0.06, Tone::Wood);
    b.shape(&[(-1.02, 1.5), (-0.4, 1.42), (-0.52, 1.25), (-0.4, 1.08), (-1.02, 1.14)], Tone::Blue);
    rifle_team(b);
    b.sandbags(-1.32, 0.0, 7, 4, 0.38);
}
/// Two soldiers at one gun on its stand.
fn rifle_team(b: &mut Brush) {
    b.put(-0.1, 0.55, 1.5).shape(&[(-0.2, 0.0), (0.2, 0.0), (0.17, 0.3), (-0.17, 0.3)], Tone::Marsh);
    for (x, y, s) in [(-0.62, 0.55, 1.15), (-0.1, 0.62, 1.4)] {
        let b = &mut b.put(x, y, s);
        b.shape(&[(-0.2, 0.0), (0.2, 0.0), (0.16, 0.3), (-0.16, 0.3)], Tone::Marsh);
        b.disc(0.03, 0.42, 0.12, Tone::Skin);
        b.shape(&arc((0.02, 0.45), 0.19, 0.17, 0.0, PI, 10), Tone::DarkLeaf);
    }
    b.line(&[(0.5, 0.96), (0.32, 0.6)], 1.3, Tone::Ink);
    b.line(&[(0.5, 0.96), (0.72, 0.6)], 1.3, Tone::Ink);
    b.bar(&[(0.15, 0.92), (0.72, 1.0)], 0.15, Tone::Iron);
    b.bar(&[(0.72, 1.0), (1.35, 1.09)], 0.07, Tone::Coal);
    b.plate(0.36, 0.66, 0.24, 0.24, Tone::DarkLeaf);
}

/// An airfield with its runway, tower and hangar.
pub fn airfield(b: &mut Brush) {
    b.ground(0.0, 0.1, 1.7, 0.72, Tone::Meadow);
    b.shape(&[(-0.95, -0.55), (0.1, -0.55), (0.62, 0.62), (0.3, 0.62)], Tone::Coal);
    for t in [0.05, 0.3, 0.52, 0.72, 0.88] {
        let (x, y, w) = (-0.4 + t * 0.84, -0.53 + t * 1.14, 0.045 * (1.0 - t * 0.65));
        b.flat(&[(x - w, y), (x + w, y), (x + w + 0.07, y + 0.12), (x - w + 0.08, y + 0.12)], Tone::Snow);
    }
    // The hangar.
    b.dome(-0.85, 0.5, 0.62, 0.55, Tone::Iron);
    b.shape(&arc((-0.85, 0.5), 0.44, 0.4, 0.0, PI, 14), Tone::Ink);
    // The tower.
    b.block(0.95, 0.3, 0.3, 0.9, Tone::Wall);
    b.shape(&[(0.86, 1.2), (1.34, 1.2), (1.46, 1.5), (0.74, 1.5)], Tone::Ice);
    b.line(&[(1.1, 1.2), (1.1, 1.5)], 0.8, Tone::Ink);
    b.plate(0.7, 1.5, 0.8, 0.1, Tone::Roof);
    b.line(&[(1.1, 1.6), (1.1, 1.95)], 0.9, Tone::Ink);
    b.block(1.22, 0.3, 0.36, 0.36, Tone::Wall);
    plane(&mut b.turned(0.72, -0.12, 0.42, 1.2));
    plane(&mut b.turned(-0.98, 0.14, 0.34, -1.2));
}
/// A small plane from above, its nose up.
fn plane(b: &mut Brush) {
    b.shape(&[(-1.0, 0.2), (1.0, 0.2), (0.9, -0.14), (-0.9, -0.14)], Tone::Snow);
    b.shape(&[(-0.4, -0.72), (0.4, -0.72), (0.34, -0.95), (-0.34, -0.95)], Tone::Snow);
    b.soft(&[(0.0, 0.9), (0.15, 0.5), (0.1, -0.9), (-0.1, -0.9), (-0.15, 0.5)], Tone::Roof);
}

/// Soldiers who come down by parachute.
pub fn parachutes(b: &mut Brush) {
    for (x, y, s) in [(-1.1, 0.5, 0.75), (1.1, 0.35, 0.85), (0.0, -0.65, 1.1)] {
        let b = &mut b.put(x, y, s);
        for x in [-0.66, -0.22, 0.22, 0.66] {
            b.line(&[(x, 0.9), (0.0, 0.28)], 0.7, Tone::Ink);
        }
        b.person(0.0, -0.35, 0.72, Tone::Marsh, Tone::DarkLeaf);
        let mut edge = arc((0.0, 0.9), 0.7, 0.62, 0.0, PI, 18);
        edge.extend([(-0.46, 0.99), (-0.23, 0.9), (0.0, 0.99), (0.23, 0.9), (0.46, 0.99)]);
        b.shape(&edge, Tone::Sand);
        let mut side = arc((0.0, 0.9), 0.67, 0.59, 0.1, PI / 2.0, 9);
        side.extend([(0.2, 1.3), (0.23, 0.94), (0.46, 1.0)]);
        b.flat(&side, Tone::Dune);
        b.curve(&[(-0.23, 0.9), (-0.17, 1.25), (0.0, 1.52)], 0.8, Tone::Ink);
        b.curve(&[(0.23, 0.9), (0.17, 1.25), (0.0, 1.52)], 0.8, Tone::Ink);
    }
    transport(&mut b.put(0.1, 1.75, 0.8));
}
/// The plane they jumped from.
fn transport(b: &mut Brush) {
    b.shape(&[(-1.0, 0.1), (-1.4, 0.62), (-1.15, 0.62), (-0.7, 0.16)], Tone::Marsh);
    b.soft(&[(1.3, 0.0), (0.95, 0.2), (-0.4, 0.2), (-1.3, 0.14), (-0.5, -0.18), (0.95, -0.18)], Tone::Marsh);
    b.shape(&[(0.9, 0.16), (1.18, 0.1), (1.22, 0.0), (0.9, 0.0)], Tone::Ice);
    b.shape(&[(0.5, 0.05), (-0.1, -0.5), (-0.4, -0.5), (-0.05, 0.05)], Tone::DarkLeaf);
    b.bar(&[(0.0, -0.2), (0.4, -0.2)], 0.12, Tone::Iron);
    b.line(&[(0.5, -0.45), (0.5, 0.05)], 1.3, Tone::Ink);
}

/// An army camp of today.
pub fn camp(b: &mut Brush) {
    b.ground(0.0, 0.1, 1.75, 0.34, Tone::Dune);
    b.line(&[(0.1, 0.3), (0.1, 1.75)], 1.0, Tone::Ink);
    for x in [-0.5, 0.7] {
        b.line(&[(0.1, 1.6), (x, 0.7)], 0.6, Tone::Ink);
    }
    b.turned(0.16, 1.56, 1.0, 0.9).oval(0.0, 0.0, 0.1, 0.2, Tone::Snow);
    b.spot(0.1, 1.77, 0.05, 0.05, Tone::Roof);
    for (x, y, s, color) in
        [(-0.6, 0.3, 0.85, Tone::Marsh), (0.85, 0.3, 0.85, Tone::Sand), (-0.55, -0.06, 1.0, Tone::Sand)]
    {
        tent(&mut b.put(x, y, s), color);
    }
    b.plate(0.42, -0.02, 0.34, 0.26, Tone::DarkLeaf);
    b.plate(0.78, -0.02, 0.34, 0.26, Tone::Marsh);
    b.plate(0.6, 0.24, 0.34, 0.24, Tone::Marsh);
    b.person(1.32, -0.08, 0.74, Tone::Marsh, Tone::DarkLeaf);
    b.line(&[(1.18, 0.24), (1.5, 0.5)], 1.3, Tone::Ink);
}
/// A long tent with a round roof, its door to the left.
fn tent(b: &mut Brush, color: Tone) {
    let edge = [
        (-0.95, 0.0),
        (0.95, 0.0),
        (0.95, 0.45),
        (0.76, 0.78),
        (0.5, 0.86),
        (-0.5, 0.86),
        (-0.8, 0.72),
        (-0.95, 0.4),
    ];
    b.shape(&edge, super::modernwar_props::dark(color));
    b.shape(
        &[(-0.95, 0.0), (0.02, 0.0), (0.02, 0.4), (-0.14, 0.72), (-0.45, 0.87), (-0.78, 0.72), (-0.95, 0.4)],
        color,
    );
    b.flat(&[(-0.68, 0.0), (-0.24, 0.0), (-0.24, 0.42), (-0.46, 0.58), (-0.68, 0.42)], Tone::Ink);
    for x in [0.34, 0.66] {
        b.line(&[(x, 0.02), (x, 0.5), (x - 0.12, 0.84)], 0.8, Tone::Ink);
    }
}
