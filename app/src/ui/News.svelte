<script lang="ts" module>
  /** Names the newest entry; seen once this is what localStorage has. */
  export const NEWEST = '2027-01-02 cap';
  const KEY = 'shadowgrove-news';
  export const unseen = () => localStorage.getItem(KEY) !== NEWEST;
  export const seen = () => localStorage.setItem(KEY, NEWEST);
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import { language, t } from '../lib/i18n.svelte';
  import Dialog from './Dialog.svelte';

  let { onclose }: { onclose: () => void } = $props();
  onMount(seen);

  // In the words of somebody who uses it, not of somebody who builds it.
  const ALL = $derived([
    {
      day: '2027-01-02',
      what: [
        [t('Every shape everywhere'), t('Square, diamond, round or with more sides: each of them now works on the wall, in a corner and on the ceiling.')],
        [t('Width and height'), t('Set them one by one: a round lamp becomes an oval, a square a rectangle, a diamond slim or flat. The lock keeps the shape regular.')],
        [t('Fixed on the way'), t('A picture that goes through the whole cover of a corner lamp now also has a clean back.')],
        [t('The cap follows at once'), t('Move your picture and the part on the light holder\'s cap moves with it, just like the one on the cover. So both are easy to line up.')],
      ],
    },
    {
      day: '2027-01-02',
      what: [
        [t('Finer bridges'), t('Bridges are only as wide as they have to be, so more of your picture shows. Heavy pieces get wider ones, and you set the widest: up to 6 mm.')],
        [t('Pictures side by side'), t('Drop several pictures at once and they spread out around the lamp, so you see every one of them.')],
        [t('Fixed on the way'), t('Very wide bridges on heavy pieces no longer stop the lamp from being made. Logos on the cover stay visible from far away.')],
        [t('Safety'), t('The button for Impressum and privacy now also says how to test a lamp before you hang it up. The build guide has this test as a step.')],
      ],
    },
    {
      day: '2027-01-01',
      what: [
        [t('Several pictures on one lamp'), t('Add a logo, a name or a second picture. Move, size and turn each one on its own. One of them can sit on the lamp\'s cover.')],
        [t('Drop several pictures at once'), t('They all land on the same lamp, next to each other.')],
        [t('Choose how pictures mix'), t('A picture can add shadow or light to the one behind it, cut out of it, cover it, or show wherever only one of them is dark. Drag the pictures in the list to change their order.')],
        [t('Names and texts'), t('Type something, pick one of five fonts or use your own, and it becomes the shadow.')],
        [t('Your own fonts'), t('Use a font file or one from your computer. It is saved with the project.')],
        [t('My lamps'), t('Keep as many lamps as you like in your browser and come back to them later.')],
        [t('Your own wall'), t('Take a photo of your wall and see the shadow on it at its real size.')],
        [t('Deeper colours on the cover'), t('You choose how deep the two-colour picture goes, up to right through. That is good for glow filament. The little cap in the middle can join in.')],
        [t('Three batteries for the star LED'), t('Two were too weak for it. The lamp now has room for three, AAA or AA, and needs one small resistor more.')],
        [t('Shadowgrove as an app'), t('Your browser can install it, and it works without internet. When there is something new, it tells you.')],
        [t('Found a problem?'), t('The ladybug button lets you report it.')],
        [t('And smaller things'), t('Magnets are off at first now, and a button resets all settings. Paste a picture with Ctrl+V. Changes blend softly. Light and dark can switch together with the surroundings. The sides of the shade can carry numbers. Your project is in the download. A rare hole in round shades is gone.')],
        [t('Smaller things again'), t('A name stays in one colour across the picture behind it. Long file names fit the sidebar. A privacy notice says what stays in your browser.')],
      ],
    },
    {
      day: '2027-01-01',
      what: [
        [t('Ten languages'), t('Pick yours with the flag at the top right.')],
        [t('More switches'), t('Rectangular switches and small toggle switches, and a push button of any size.')],
        [t('Neater bridges'), t('On regular pictures such as stars, the bridges are spread evenly too.')],
        [t('Easier wiring'), t('A small ramp inside the lamp leads the wires to the LED.')],
      ],
    },
    {
      day: '2026-12-31',
      what: [[t('The usual USB-C sockets'), t('Small boards and sockets that screw on, with a drawing of each so that you find yours.')]],
    },
    {
      day: '2026-12-30',
      what: [
        [t('A brighter LED'), t('A 1 W star LED as a second choice. It is brighter and its shadow is sharper.')],
        [t('Corner lamp'), t('A lamp that folds into the corner of a room and throws one picture over both walls.')],
        [t('See changes at once'), t('The shadow follows while you drag and turn the picture.')],
        [t('Lines to snap to'), t('The picture catches on the middle and on straight angles. You can switch that off.')],
        [t('Building step by step'), t('A moving guide shows how everything goes together, and a list says what to buy.')],
        [t('Stronger bridges'), t('You decide how much a piece must hold before it gets extra bridges.')],
        [t('Moving the view'), t('Zoom and move the view with the mouse over the picture too.')],
        [t('Ceiling lamp'), t('Seen from below, the picture on the ceiling is now the right way up.')],
      ],
    },
    {
      day: '2026-12-29',
      what: [[t('The first Shadowgrove'), t('Turn a picture into a lamp for the wall or the ceiling, with a round or cornered shade, batteries or USB-C, and files ready to print.')]],
    },
  ]);
  const date = $derived(new Intl.DateTimeFormat(language.tag, { dateStyle: 'long', timeZone: 'UTC' }));
</script>

<Dialog title={t('What\'s new')} {onclose}>
  {#each ALL as e, i (i)}
    {#if e.day !== ALL[i - 1]?.day}<h3>{date.format(new Date(e.day))}</h3>{/if}
    <dl>
      {#each e.what as [name, text] (name)}<dt>{name}</dt><dd>{text}</dd>{/each}
    </dl>
  {/each}
</Dialog>

<style>
  h3 {
    margin-top: 14px;
    font-size: 13px;
    font-weight: 600;
    color: var(--key);
  }
  dl {
    margin: 0;
    display: grid;
    gap: 2px;
  }
  dt {
    margin-top: 8px;
    font-weight: 620;
  }
  dd {
    margin: 0;
    color: var(--soft);
    text-wrap: pretty;
  }
</style>
