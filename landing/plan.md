
## Built and rendered (2026-12-14 evening)

Page: index.html, Arabic, RTL, palette white-link-blue (dealt for retail), type IBM Plex Sans Arabic
(the kit's type library has no Arabic pairing, so this is a stated deviation from start.mjs types),
hero centred with the product's own screen in the frame.

Renders: shots/r1440.png and shots/r390.png, shot with the kit's shoot.mjs.

Gate: OPEN, and the open findings are dominated by the kit's Latin/LTR assumptions rather than by the
page: copy-headline and copy-fact test the h1 against English category words and want a digit in it,
stagger / container-edges / off-grid / row-lines measure left-hand container lines that an RTL page
mirrors, and moment-none is the dealt moment not yet mounted. No kit file was edited and no waiver
was written to hide these; they are recorded here as an open class - an RTL pass on the checker, or
an accepted divergence for Arabic pages, is a decision, not a fix.

Privacy note: the contacts capture (names + +20 phone numbers) was NOT used, and that section was
dropped rather than shipped.

## Accepted divergences — recorded 15 Dec 2026, at Main's direction

Main reviewed the Arabic whatsclaw render and accepted this class as a divergence, by class rather than by count. No kit file was edited and no waiver was spent on it.

**Class: the checker reads one direction only (affects every Arabic page).**
- `copy-headline`, `copy-fact`: the checker looks for an English category noun and a Latin digit in the h1. An Arabic h1 names the thing in Arabic, so both fire whatever the copy says.
- `stagger`, `off-grid`, `col-edge` / `edge-left`, `container-edges`, `lines`, `row-lines`: the checker measures whether rows and boxes share one *left* edge. On a mirrored page the shared edge is the right one, and the varying lengths of right-aligned Arabic text read as misalignment.

**Class: no dealt moment on the Arabic pages.** `moment-none` fires because the moment that is mounted (`liquid-type`) is not carried on the Arabic builds. Stated as a gap, not passed off as dealt.

**Stated deviation, not a dealt pairing:** the type is IBM Plex Sans Arabic. The kit's type library has no Arabic pairing, so the Arabic pages are not using a pairing the kit supplied.

## Standing rules from Sabry, applied from 15 Dec 2026

**Modern Standard Arabic.** All Arabic copy is فصحى, not Egyptian colloquial. Technical terms a buyer would say in English (webhook, endpoint, Docker, API, Business API) stay in English inside the Arabic sentence.

**Arabic locale figures.** In the Arabic build, numbers and dates are formatted with the `ar-EG` locale, so Arabic-Indic digits and Arabic grouping: ١٬٢٤٨ rather than 1,248, and the same locale governs dates and times. Formatted through the platform's own locale formatting, not a hand-rolled digit map. Exception: phone numbers, ids, reference numbers and codes that someone dials, copies or reads back stay in Latin digits. The English build stays Latin throughout.

**Brand.** The campaign product is campclaw. The wordmark is Latin `campclaw` in both builds.

**Class: the kit's one-section-one-screen model (accepted 15 Dec 2026, all six pages).**
Every section on these pages takes its height from its copy instead of a fixed screen (`height: var(--h,1)*100svh` in the kit is overridden per page). The gate's `one-section`, `section-height`, `section-tile`, `screen-height` and `neighbour` checks measure the model that was deliberately removed, so their findings carry no information about these pages: nine to eleven of a given page's count is this class. Recorded as accepted rather than fixed, because the height change was the decision. The checker is untouched and no waiver is spent on it.

**Class: no product moment, and a questions section that is only text (accepted 15 Dec 2026, Main's ruling).**
`moment-none` fires because these pages carry no dealt moment. A landing page whose product is a screen does not get a decorative moment invented for it: the artefact is the proof, and a type effect or a shader would be decoration the page does not need. `text-only` fires on the questions section, which is text by nature; a questions section that carried a picture would be a captioned gallery, which is the failure mode this project set out to avoid. Both are recorded as accepted rather than silenced, and neither was fixed by manufacturing content.

**one-heading (recorded 15 Dec 2026, at Main's direction).** Two section headings can show whole on one screen (2 of 65 scroll positions, 3%). With sections sized to their copy instead of a screen, that follows from the same height change as the class above and is not a page defect.
