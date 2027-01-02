/** The engine's spec and answers, as JSON (crates/shadowgrove-core/src/spec.rs, shade.rs). */
export type Mode = 'wall' | 'corner' | 'ceiling';
export type Power = 'battery' | 'usb_c';
export type UsbMount = 'board' | 'plate';
export type SwitchKind = 'button' | 'slot';
export type LedKind = 'hat' | 'star';
export type Cells = 'aaa' | 'aa';
export type CoverPicture = 'none' | 'inlay' | 'glued';
export type Joins = 'adds' | 'lights' | 'cuts' | 'either' | 'covers';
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
  surround: boolean;
  threshold: number;
  smooth: number;
  /** Only for the page: of several pictures, what this one does with those behind it. */
  joins: Joins;
}

export interface Spec {
  mode: Mode;
  sides: number;
  /** A square that stands on a corner. */
  pointed: boolean;
  /** Height stretched against the width; 1 is the regular shape. */
  tall: number;
  one_piece: boolean;
  half: number;
  led_height: number;
  viewer: number;
  reach: number;
  blackout: boolean;
  disc_height: number;
  ceiling: number;
  thickness: number;
  placement: Placement;
  hidden: number;
  seed: number;
  min_width: number;
  bridges: boolean;
  bridge_width: number;
  braces: boolean;
  load: number;
  power: Power;
  cells: Cells;
  usb_mount: UsbMount;
  usb_width: number;
  usb_length: number;
  usb_height: number;
  usb_thickness: number;
  switch_kind: SwitchKind;
  switch_hole: number;
  switch_head: number;
  slot_width: number;
  slot_height: number;
  slot_rim: number;
  magnets: boolean;
  magnet_d: number;
  magnet_h: number;
  frame_tabs: boolean;
  tab_height: number;
  tab_width: number;
  tab_thickness: number;
  clearance: number;
  led_kind: LedKind;
  led_d: number;
  led_spot: number;
  clear_tube: boolean;
  tube_outer: number;
  tube_inner: number;
  tube_length: number;
  cover_picture: CoverPicture;
  cover_depth: number;
  cap_picture: boolean;
  side_numbers: boolean;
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

export const FONTS = ['plain', 'round', 'script', 'serif', 'stencil'] as const;
export type Font = (typeof FONTS)[number];

/** A font file of the user's. It goes along in the project, so the text can still be changed elsewhere. */
export interface OwnFont {
  name: string;
  url: string;
}

export type Source = ({ type: 'pattern' } & Pattern) | { type: 'image'; name: string; url: string; as_drawn?: boolean } | { type: 'text'; text: string; font: Font; own?: OwnFont };

export interface PartHead {
  name: string;
  file: string;
  group: 'base' | 'cover' | 'shade' | 'test' | 'loose';
  count: number;
  points: number;
  triangles: number;
  size: Vec3;
  turn: number[][];
  /** Printed inside the part before it. */
  inside: boolean;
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
  /** How wide each of them is, in mm. */
  bridge_widths: number[];
  /** Of the bridges: those that only share the weight. */
  braces: number;
  /** Pieces still held by too little. */
  weak: number;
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
  /** How wide the shade can be at the height it has, and how tall at its width: least and most, in mm. */
  ranges: [[number, number], [number, number]];
  switch: { angle: number; z: number; from: number };
  steps: Step[];
  needs: Need[];
  kit: Kit;
}
/** Something to buy. */
export interface Need {
  id: string;
  count: number;
  name: string;
  text: string;
}
/** One step of building the lamp. */
export interface Step {
  id: string;
  title: string;
  text: string;
}
/** Where the bought things go; explained in the engine's base.rs. */
export interface Kit {
  floor: number;
  foot: number;
  base_half: number;
  base_height: number;
  switch_wall: number;
  nut: number;
  deep: number;
  magnets: [number, number][];
  hook: [number, number];
  stem: number;
  arms: number;
  /** Outer and inner radius, lower and upper end. */
  tube: [number, number, number, number] | null;
  bay: [Vec3, Vec3] | null;
  /** How far it is turned round the axis. */
  bay_turn: number;
  /** How far out the front of the USB-C board or plate is, and how high its lower side. */
  usb: [number, number] | null;
  usb_angle: number;
}

/** Darkness per pixel, rows from the top. */
export interface Ink {
  w: number;
  h: number;
  data: Uint8Array;
  /** Pixels from the middle to the edge of a round picture; 0 for one that fills its rectangle. */
  round: number;
  /** A regular picture: it can be made exactly even. */
  uneven?: boolean;
  /** Of a text: the height of its letters in pixels. */
  em?: number;
}

export const DEFAULTS: Spec = {
  mode: 'wall',
  sides: 4,
  pointed: false,
  tall: 1,
  one_piece: false,
  half: 50,
  led_height: 100,
  viewer: 2000,
  reach: 0.9,
  blackout: false,
  disc_height: 110,
  ceiling: 1700,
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
    surround: false,
    threshold: 0.5,
    smooth: 0,
    joins: 'adds',
  },
  hidden: 0,
  seed: 1,
  min_width: 0.8,
  bridges: true,
  bridge_width: 1,
  braces: true,
  load: 10,
  power: 'battery',
  cells: 'aaa',
  usb_mount: 'board',
  usb_width: 21.5,
  usb_length: 12.5,
  usb_height: 6.8,
  usb_thickness: 1.5,
  switch_kind: 'button',
  switch_hole: 12,
  switch_head: 14,
  slot_width: 19,
  slot_height: 13,
  slot_rim: 1.2,
  magnets: false,
  magnet_d: 6,
  magnet_h: 2,
  frame_tabs: false,
  tab_height: 5,
  tab_width: 24,
  tab_thickness: 1.6,
  clearance: 0.2,
  led_kind: 'hat',
  led_d: 5,
  led_spot: 1.6,
  clear_tube: false,
  tube_outer: 20,
  tube_inner: 16,
  tube_length: 40,
  cover_picture: 'none',
  cover_depth: 0.6,
  cap_picture: false,
  side_numbers: false,
  bed: [250, 250, 250],
  cell: 0.15,
};
