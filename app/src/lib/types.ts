/** The engine's spec and answers, as JSON (crates/shadowgrove-core/src/spec.rs, shade.rs). */
export type Mode = 'wall' | 'corner' | 'ceiling';
export type Power = 'battery' | 'usb_c';
export type Vec3 = [number, number, number];

export interface Placement {
  layout: 'flat' | 'ring';
  x: number;
  y: number;
  width: number;
  rotation: number;
  ring_height: number;
  ring_repeat: number;
  invert: boolean;
  threshold: number;
  smooth: number;
}

export interface Spec {
  mode: Mode;
  sides: number;
  one_piece: boolean;
  half: number;
  led_height: number;
  reach: number;
  disc_height: number;
  ceiling: number;
  corner: number;
  corner_side: 'left' | 'right';
  thickness: number;
  placement: Placement;
  hidden: number;
  seed: number;
  min_width: number;
  bridges: boolean;
  bridge_width: number;
  power: Power;
  switch_hole: number;
  switch_head: number;
  magnets: boolean;
  magnet_d: number;
  magnet_h: number;
  clearance: number;
  led_d: number;
  bed: Vec3;
  cell: number;
}

export const PATTERNS = ['tree', 'mandala', 'stars', 'cells', 'leaves', 'skyline', 'forest', 'mountains'] as const;
export type PatternKind = (typeof PATTERNS)[number];
export interface Pattern {
  kind: PatternKind;
  seed: number;
  detail: number;
}

export type Source = ({ type: 'pattern' } & Pattern) | { type: 'image'; name: string; url: string };

export interface PartHead {
  name: string;
  file: string;
  group: 'base' | 'cover' | 'shade' | 'test' | 'loose';
  count: number;
  points: number;
  triangles: number;
  size: Vec3;
  turn: number[][];
  fits: boolean;
  closed: boolean;
  grams: number;
}

export interface Part extends PartHead {
  positions: Float32Array;
  indices: Uint32Array;
}

export interface Report {
  islands: number;
  loose: number;
  crumbs: number;
  bridges: [Vec3, Vec3][];
  behind_base: number;
  out_of_reach: number;
  dead_zone: [number, number][];
  reach: [number, number][];
  shade_height: number;
  strip: number;
}

export interface Built {
  parts: Part[];
  report: Report | null;
  spec: Spec;
  notes: string[];
  least_half: number;
  switch: { angle: number; z: number; from: number };
}

/** Darkness per pixel, rows from the top. */
export interface Ink {
  w: number;
  h: number;
  data: Uint8Array;
}

export const DEFAULTS: Spec = {
  mode: 'wall',
  sides: 4,
  one_piece: false,
  half: 50,
  led_height: 100,
  reach: 0.9,
  disc_height: 110,
  ceiling: 1700,
  corner: 180,
  corner_side: 'right',
  thickness: 2,
  placement: {
    layout: 'flat',
    x: 0,
    y: 0,
    width: 640,
    rotation: 0,
    ring_height: 230,
    ring_repeat: 1,
    invert: false,
    threshold: 0.5,
    smooth: 0,
  },
  hidden: 0,
  seed: 1,
  min_width: 0.8,
  bridges: true,
  bridge_width: 1,
  power: 'battery',
  switch_hole: 12,
  switch_head: 14,
  magnets: true,
  magnet_d: 6,
  magnet_h: 2,
  clearance: 0.2,
  led_d: 5,
  bed: [250, 250, 250],
  cell: 0.15,
};
