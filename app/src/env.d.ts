declare module '*.wasm?url&inline' {
  const url: string;
  export default url;
}
/** The fonts installed on the computer, after asking the user. Only Chrome and its kin have it. */
declare function queryLocalFonts(): Promise<{ family: string; fullName: string; style: string; blob(): Promise<Blob> }[]>;
declare module '@fontsource-variable/red-hat-display';
declare module '@fontsource-variable/red-hat-text';
