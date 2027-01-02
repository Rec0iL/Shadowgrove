<script module lang="ts">
  /** Put in when the page is built (vite.config.ts); without it there is no Impressum to show. */
  declare const __LEGAL__: { name: string; street: string; city: string; email: string } | null;
  export const LEGAL = __LEGAL__;
</script>

<script lang="ts">
  import { say, t } from '../lib/i18n.svelte';
  import Choice from './Choice.svelte';
  import Dialog from './Dialog.svelte';

  let { onclose }: { onclose: () => void } = $props();
  let page = $state<'safety' | 'imprint' | 'privacy'>('safety');
  let mail = $state('');
  const reveal = () => (mail = new TextDecoder().decode(Uint8Array.from(atob(LEGAL!.email), (c) => c.charCodeAt(0))));
</script>

<Dialog title={t('Safety')} {onclose}>
  {#if LEGAL}
    <div class="pages"><Choice label={t('Safety')} hidden value={page} options={[{ value: 'safety', label: t('Safety') }, { value: 'imprint', label: 'Impressum' }, { value: 'privacy', label: 'Datenschutz' }]} onpick={(v) => (page = v)} /></div>
  {/if}
  {#if page === 'safety'}
    <h3>{t('In short')}</h3>
    <p>{say('Shadowgrove is a hobby project. A lamp from it is not a tested or certified product. You build, wire and use it at your own responsibility.')}</p>
    <h3>{t('Test it before you hang it up')}</h3>
    <p>{t('This test is a must for every lamp:')}</p>
    <ol>
      <li>{t('Before you connect batteries or USB: check every joint, and that no bare wires touch.')}</li>
      <li>{t('Let the lamp run for two hours on a surface that cannot burn, and stay with it.')}</li>
      <li>{t('Does something get too hot to touch, does it smell or does the plastic go soft? Switch the lamp off, disconnect it and find the cause. Do not use it before that is solved.')}</li>
    </ol>
    <h3>{t('When it is in use')}</h3>
    <ul>
      <li>{say('Use the parts and resistors from the list, and a USB power supply from a maker you trust.')}</li>
      <li>{say('Never cover the lamp. Switch it off when you go out or to sleep.')}</li>
      <li>{say('It is made for dry rooms, not for the bathroom or outdoors.')}</li>
    </ul>
    <h3>{t('No warranty')}</h3>
    <p>{say('Plans, files and texts come without warranty. As far as the law allows, there is no liability for damage from building or using a lamp. Rights that the law gives you in any case stay as they are.')}</p>
    <p>{say('If you sell lamps, you are the one who has to follow the product and safety rules of your country.')}</p>
  {:else if page === 'imprint'}
    <div lang="de">
      <h3>Angaben gemäß § 5 DDG</h3>
      <p>{LEGAL!.name}<br />{LEGAL!.street}<br />{LEGAL!.city}</p>
      <h3>Kontakt</h3>
      <p>E-Mail: {#if mail}<a href="mailto:{mail}">{mail}</a>{:else}<button class="link" onclick={reveal}>anzeigen</button>{/if}</p>
      <h3>Verantwortlich für den Inhalt nach § 18 Abs. 2 MStV</h3>
      <p>{LEGAL!.name}, Anschrift wie oben.</p>
    <h3>Haftung für Inhalte und Links</h3>
    <p>Shadowgrove ist ein Hobbyprojekt. Die Inhalte sind mit Sorgfalt erstellt, für Richtigkeit und Vollständigkeit gibt es keine Gewähr. Auf verlinkte Seiten Dritter besteht kein Einfluss, für deren Inhalte sind die jeweiligen Betreiber verantwortlich. Bei Hinweisen auf Rechtsverstöße werden betroffene Inhalte oder Links umgehend entfernt.</p>
    <h3>Urheberrecht und Lizenz</h3>
    <p>Der Quellcode steht wahlweise unter der MIT- oder der Apache-2.0-Lizenz: <a href="https://github.com/Rec0iL/Shadowgrove" target="_blank" rel="noopener">github.com/Rec0iL/Shadowgrove</a>.</p>
    </div>
  {:else}
    <div lang="de">
    <h3>Kurz gesagt</h3>
    <p>Keine Cookies, keine Werbung, keine Auswertung deines Besuchs. Bilder, Schriften, Fotos und Lampen bleiben auf deinem Gerät.</p>
    <h3>Verantwortlich</h3>
    <p>Name und Kontakt stehen im Impressum.</p>
    <h3>Aufruf der Seite</h3>
    <p>Die Seite liegt bei GitHub Pages, einem Dienst von GitHub, Inc., 88 Colin P. Kelly Jr. St., San Francisco, CA 94107, USA. Beim Aufruf, und wenn die Seite nach einer neuen Version sieht, erfährt GitHub technisch bedingt deine IP-Adresse. Laut GitHub wird sie <a href="https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages#data-collection" target="_blank" rel="noopener">aus Sicherheitsgründen protokolliert und gespeichert</a>. Ich habe keinen Zugriff auf diese Protokolle; wie lange sie aufbewahrt werden, bestimmt GitHub.</p>
    <p>Rechtsgrundlage ist Art. 6 Abs. 1 lit. f DSGVO, das berechtigte Interesse daran, die Seite sicher und zuverlässig bereitzustellen. Dabei können Daten in die USA gelangen. GitHub ist nach eigenen Angaben unter dem EU-U.S. Data Privacy Framework zertifiziert. Mehr dazu in der <a href="https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement" target="_blank" rel="noopener">Datenschutzerklärung von GitHub</a>.</p>
    <h3>Was in deinem Browser bleibt</h3>
    <p>Damit deine Arbeit nicht verloren geht und die Seite ohne Internet läuft, speichert sie in deinem Browser: deine Lampen mit ihren Bildern und Schriften, ein Foto deiner Wand, wenn du eins nimmst, Sprache und Einstellungen sowie eine Kopie der Seite selbst. Nichts davon wird übertragen. Das Speichern ist für die Funktionen nötig, die du nutzt (§ 25 Abs. 2 Nr. 2 TDDDG), deshalb gibt es kein Cookie-Banner. Löschen kannst du alles in den Einstellungen deines Browsers bei den Websitedaten.</p>
    <h3>Links und E-Mails</h3>
    <p>Ko-fi und GitHub sind nur verlinkt. Erst wenn du einen Link anklickst, erfahren diese Anbieter von deinem Besuch, dann gelten deren Datenschutzregeln. Was du in das Formular für Fehler auf GitHub schreibst, ist öffentlich. Schreibst du mir eine E-Mail, verwende ich deine Angaben nur, um dir zu antworten (Art. 6 Abs. 1 lit. f DSGVO), und lösche sie, sobald sie nicht mehr gebraucht werden.</p>
    <h3>Deine Rechte</h3>
    <p>Du hast das Recht auf Auskunft, Berichtigung, Löschung, Einschränkung der Verarbeitung und Datenübertragbarkeit (Art. 15 bis 20 DSGVO). Einer Verarbeitung aufgrund berechtigter Interessen kannst du widersprechen (Art. 21 DSGVO). Außerdem kannst du dich bei einer Datenschutz-Aufsichtsbehörde beschweren.</p>
    <p>Stand: 1. Januar 2027</p>
    </div>
  {/if}
</Dialog>

<style>
  div {
    display: grid;
    gap: 6px;
  }
  ol,
  ul {
    display: grid;
    gap: 6px;
    margin: 0;
    padding-left: 22px;
  }
  h3 {
    margin-top: 10px;
    font-size: 15px;
    font-weight: 620;
  }
  p,
  li {
    color: var(--soft);
    overflow-wrap: anywhere;
  }
  a,
  .link {
    color: var(--key);
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  @media (max-width: 819px) {
    .pages :global(label) {
      padding-inline: 2px;
      font-size: 13px;
    }
  }
</style>
