# Progress

Ordered list of what is left, and the state of each. A slice is done when its own command is green,
it is merged into `develop`, pushed, verified on the remote, and its branch is deleted.

## Done

- Architecture map, whatsclaw gap list, rewrite plan (`docs/rewrite/01`-`03`).
- Slice 0: the app runs end to end - signed whatsclaw ingest, dedupe, reading, offer/request rows,
  media fetch through the server, login, create-user command (`docs/rewrite/04`-`07`).
- Slice 0r: offers and requests read through the oRPC contract; `listings` retired
  (`docs/rewrite/08`). Tests run for real: the media tests were never awaited and now are, on an
  in-memory sqlite database; the adapter tests are collected.
- Slice 0s: the send path. `POST /api/messages/text` with `X-Api-Key` from config, one message row
  written after the gateway answers, carrying either whatsclaw's id and the sent state or the
  failure code the screen shows. Proved live both ways (sent, and a refused connection recorded as
  `failed`).
- Slice 0v: the webhook receiver answers before the work. The message row is the only synchronous
  write; the reading and the media fetch are queued from a task spawned after the response, so a slow
  reader cannot hold up whatsclaw's fan-out to the other endpoints on the session. The whole test
  suite runs green for the first time - `cargo test` across all targets, not just `--lib`.
- Slice 2c: the offers and requests screens stop telling a reader things that are not true. One status
  vocabulary (`src/lib/status.ts`) feeds both the chips and the badge in a row, and the rows carry the
  server's own status code with `statusLabel` naming it, so a chip cannot offer a status the rows never
  show. `GET /api/offers` and `GET /api/requests` take `?status=`, validated against their own enums -
  an offer is never `fulfilled` and a request is never `expired`, and asking for the other list's word
  is 422 rather than an empty page. The Urgent column is gone because nothing computes urgency; the
  Source column that rendered a nil group id is gone; the Matches column is a link to the pairs that
  exist rather than a count of zero.
- Slice 1z: weights, and the matcher resolves spellings. **Replaced, 2026-12-21 - see the note under
  "Closed, with what it was"; this slice described a `match_weights` table and a `score()` that are not
  in the tree.** What survived from it is the half that mattered: a post's spelling resolves to the
  medication it belongs to through the curated names and spellings, and that resolution now happens
  where the decision is made (`services/aliases.rs`, read by the matcher in `handlers/matches.rs`), so
  the model is asked to compare medications rather than the words two shops typed.
- Slice 1x: priority medications. `priority_medications` holds one row per master medication, with a
  nullable `active_from` that means "from the beginning" when it is empty - the truer statement for a
  medication that was always prioritised than a date invented the day someone typed it in. Three
  routes: the list carries the medication's name and form in one response, marking a medication twice
  is 409 and an unknown one 404, and removing a priority leaves the medication alone. The page picks
  from the medications already named, takes an optional date, and shows "from the beginning" when
  there is none.
- Slice 1l: the matcher. `GET /api/matches` answers each pairing with both sides in one response,
  `POST /api/matches/run` pairs every active offer with every active request for the same medication
  and answers how many it added (a second run adds nothing - the test pins that), `PATCH
  /api/matches/{match}` records the reviewer's status and note with `reviewed_at` from the database's
  own clock. A model decides a pair, not a rule: `services/match_parser.rs` is asked which of the open
  posts this one belongs with, answers with ids and reasons, and `[]` means none. (This was `score()`
  with stored weights when the slice was written; replaced 2026-12-21, see "Closed, with what it was".) The page-number ceiling moved to `pages::last_page`, so the one expression the
  messages list also needed lives in one place. All three routes are on the contract and checked
  against the running server.
- Slice 0t: the contract client is built on first use, so importing a module no longer needs a
  browser; the send-path hook tests collect again.

- Slice 2j: the audit feed. `audit_events` records one row per decision worth explaining later -
  who, what action, on what subject, and the note they wrote - and `audit::record` is the single
  place that writes it, so every recorded action looks the same. Confirming or rejecting a match
  records `match.confirmed` / `match.rejected` / `match.pending` with the signed-in person's id;
  `GET /api/audit-events` answers the newest 200 with the actor's name joined in one query, and
  `/audit` renders them. `actor_id` is nullable because the system can decide, and the screen says
  "the system" rather than inventing a person. The insert does not turn a successful confirmation
  into a 500: a failed audit write is logged and the decision stands. Two things this cost, both
  worth knowing: `constrained()` pluralises the column name, so `actor_id` pointed at a table called
  `actors` and every insert failed at runtime - it is `references("users")` now; and the route-set
  case went red the moment the route existed, which is what it is for.
  The frame also caught a wrong number that no test would have: `current_timestamp` writes a
  zone-less text ("2026-12-17 16:38:17"), a browser reads that as local time, so a decision made at
  18:38 in Cairo showed as 4:38 PM. Recorded moments now bind `laravel::now().timestamp()`, which
  carries its zone, and a case asserts the stored text ends with `Z` or `+00:00`. The same write
  shape is still in `curation.rs` (updated_at), `priority_medications.rs` (created_at/updated_at) and
  `weights.rs` (updated_at); none of those reach a screen yet, and each is the same two-line fix
  when it does.

### The filter toolbar, last form on TanStack Form (2026-12-21)

The raw messages toolbar was the one form still holding its own `useState` and calling the page with
a spread of the props its render had closed over. It is on `useForm` now, validated by the contract's
own `MessageFilter` rather than by a second copy of the rules, and it still owns nothing the page
owns: every change crosses the boundary once, and a reset or a sort on the page flows back in. Two
effects guard that with one serialised value, which is what stops them answering each other forever.

Three things came out of it rather than out of a plan:

- **"Clear dates" never cleared the start date.** It called the page twice, once per date, and the
  second call spread the same closed-over props, so the second write undid the first. The screen kept
  a start date it said it had cleared. Both fields are set in one change now, and a case clicks the
  control and asserts both arrive empty - red-proved by putting the one-field version back.
- **An inverted range was sent to the server**, which answered an empty page, so the screen read "no
  messages" instead of "the dates are the wrong way round". `MessageFilter` now refuses `from > to`,
  the toolbar shows the sentence where the control is, and the refused range never reaches the page.
  It validates on mount as well as on change, because a range can arrive already inverted and a
  toolbar that only complains after someone touches a control has already shown it as accepted.
- The clear-dates button had no accessible name; it has `aria-label="Clear dates"` now, which is also
  what lets the case click it by name rather than by icon.

**The two buttons, closed as a sentence rather than an answer.** "+ Add Offer" and "+ New Request"
are not in the tree and nothing replaced them: an offer or a request is what the reader makes of a
message, so a button that typed one in by hand would create a row with no message behind it - the
same lie a seeded decision tells the audit feed. They were removed, not wired, and that is the
resolution.

### A pair the shop's dictionary ruled out is never offered to the model (2026-12-23)

The finding that made this necessary: nothing refused a pair whose two sides are different medications.
The deleted weighted design compared medications, so that mistake was impossible by construction; the
matcher offered every open request as a candidate whatever it was for, and the only check on the model's
answer was that the post it named had been offered. A reviewer was the only guard.

The floor, and why it is not the rule engine the product rules out. Sabry's standing decision is that
the model reads the post and decides, with no hand-written rules and no post-processing. This does not
contradict that: it fires only when **both** names resolve to **two different curated masters**, which
means the shop has already said, in its own dictionary, that these are two different medicines.
Refusing there honours the curation rather than adding a heuristic, and it cannot refuse the case the
matcher exists for - an uncurated name resolves to nothing, not to a different master, so two spellings
nobody has taught the dictionary still reach the model and are still the model's to judge.

Three properties, each a case:
- **It refuses before the model is asked**, so there is nothing to post-process and nothing for the
  model to overrule. `a_pair_of_two_curated_medications_never_reaches_the_model` counts the model's own
  calls and asserts zero, then asserts `refused: 1` and that the reason names both medications. Red if
  the filter goes: the model is asked and pairs them (`added: 1`).
- **It does not become a rule engine.** `an_uncurated_name_still_reaches_the_model` proves an uncurated
  name still goes to the model and still pairs. Red if uncurated names are treated as their own
  medication - the refusal fires and `added` is 0.
- **The refusal is said out loud**, with its reason, the way the other run counts are: `refused` and
  `refusals[] {offer_id, request_id, reason}` in the run's answer, and the screen's sentence reports it
  - "Nothing was offered to the model: 3 pairs were between two different medications in the shop's
  dictionary" rather than "nothing was open to compare", which reads as an empty shop. Three vitest
  cases hold the sentence, including that it says nothing when nothing was refused.

The reasons are capped at fifty per run with the count kept exact, because a large table could refuse
hundreds and a screen cannot read them.

Not built, and on the record as the escape hatch: asking the model to justify a cross-medication pair
and recording it as a flagged pairing rather than a silent one. It is a second change, and doing both at
once would make it impossible to tell which one refused what.

### The landing page, and why a root `landing/` is safe (2026-12-22)

`landing/` at the repo root carries the PharmaBridge page (Arabic default, English beside it) and the
five captures. Source only: nothing deploys or publishes it, and which design is served is the owner's
call. It is the same page family as campclaw's and whatsclaw's, filed in each project's own repo so a
page with no home cannot be deleted as never published.

**Nothing builds this folder**, checked rather than assumed, because a landing page that bloats an image
or ships inside the app would be a worse outcome than no page at all:
- `docker-compose.yaml` builds only from `context: ./server` and `context: ./frontend`.
- `server/Dockerfile.rewrite` copies `.` inside `/build`, which is the `server/` directory;
  `frontend/Dockerfile.rewrite` copies `frontend/` and puts only `/app/dist` in the runtime image.
- `frontend/package.json` is `"private": true`, no Taskfile target zips or packages the tree, and
  `contract/` would pack only its own directory.

So no ignore file is needed and none was added. What the pages still want is a favicon: all three link
`favicon.svg` and the trimmed copies dropped it, so each 404s on its tab icon until one is added per
repo. The captures are older than the current build on purpose, and `landing/README.md` says so.

### Quantity is kept, shown, and not scored (2026-12-21)

The reader already extracted it: `quantity`, `unit` and `quantity_text` are on every reading, next to the
price and the expiry, and `http/terms.rs` puts all of them on every offer and request row. The fact was
in the tree and the screens did not show it, so a shop asking "how many" got nothing from a number the
post had already stated.

What changed: the offer and request tables carry a Quantity column - "20 علبه" with the sentence it was
taken from underneath, "not stated" when the post stated none, and "read without a model" when the
fallback reader produced it. The marker is the reading's own `source`, surfaced as `reading_source`,
because the distinction this app has is not "parsed or typed" - nothing lets a person type these yet -
but "read by the model" and "read without one", and a value with no marker is indistinguishable from a
checked one.

Not scored, and proved so rather than asserted: the matcher's question carries the post, the medication
and the concentration, and no quantity key. The case reads the stored `asked` from a real run and fails
if `"quantity"` appears in it. That is the honest limit of the claim too - the model reads the post text,
and "20 علبه" is in that text, so the number is visible to it; what it is not given is a field to score.

The seeder was lying about its own posts and is fixed in the same pass: five of its readings denied a
quantity their own message text plainly stated, so the column would have read "not stated" under a post
saying 20 علبه. Not invented data - the readings now state what the posts in that same file state.

### The groups sync: a renamed group is corrected, and the screen says what changed (2026-12-21)

The chats table keeps the name a group had when its first message arrived, on purpose - an old message
must not claim it came from a group called something else. The cost is that a group renamed in WhatsApp
keeps its old name here for ever, which reads as a group that no longer exists. The gateway answers
`GET /api/groups` with `{id, subject, participant_count, kind, parent}` (its own `GroupInfo`), so the
correction is one call away; `/groups` was a screen with nothing on it and now has a button.

Four rules, each a case:

- **A rename is written and reported.** `plan` compares the gateway's subject to the stored name and
  emits `Renamed { from, to }`; only a rename writes. The answer counts `renamed`, `unchanged`,
  `unknown_name`, `not_read_yet`, `not_on_session`, and carries the changes so the screen can print
  "Renamed: X → Y" rather than a number alone. A sync that quietly corrects six names and says nothing
  is a sync nobody can tell ran.
- **Idempotent.** A second press writes nothing and reports `renamed: 0, written: 0, unchanged: 1`.
  Proved by mutation: treating an agreeing name as a rename reds `a_second_sync_changes_nothing`.
- **No invented name.** A group whose `subject` is null keeps whatever it has and is counted as
  unknown; nothing writes an empty string, which is what put an unnamed row at the top of the offers
  list. Proved by mutation: blanking the stored name reds the case.
- **A count, never a roster.** `participant_count` is rendered as a Members number, with "not stated"
  when the gateway did not say, and there is no column where a list of members would go - the gateway
  does not return them and `/members` is add-and-remove only.
- **Nothing is removed.** A stored chat the gateway did not list is reported as "here but not on the
  session - nothing was removed", because a gateway answering a partial list must not be able to erase
  this shop's history. A group on the session with no messages here is reported, never inserted.

In the browser against a stand-in gateway: "3 groups on the session · 1 renamed · 0 unchanged · 2 with
no messages here yet", the rename line, and the Members column showing 42, "not stated" and 9. Pressed
again: "0 renamed · 1 unchanged", with the stored name already corrected in the table below.

### A pairing carries the question and the answer that made it (2026-12-21)

The old design guaranteed three things a model-driven matcher does not: the same two posts always scored
the same, a reviewer could inspect a number, and a shop could tune what matching valued. Two are
recoverable and one is not worth recovering. Reproducibility comes from the record, not from
determinism: a reviewer reproduces a decision by reading what the model was shown and what it said,
which is what a shop needs when it asks why two posts are together. A knob is what the model replaced -
weights would mean two matchers, one deciding and one scored, and the shop tuning the second while the
first decided. The honest levers are the curated dictionary and the priority list, which change the
input rather than the score. So: no weights, no score to inspect, and the record carries the decision.

What was missing was the record. A pairing stored the model's reason sentence and nothing else: not the
question, not the reply, not which prompt or model produced it, and no way to see what had been read at
the time - a reparse changes the reading and the basis of an old pairing would move under it silently.

Now the `matches` table carries `asked` (the exact user message, verbatim), `answer` (the raw reply,
before parsing), `model` and `prompt_version` (`match-v1`, so a decision made by older words is still
readable as one), and the review queue shows them behind a disclosure under the reason. The columns are
edited into the migration that owns the table rather than added beside it. A pairing made before this
record existed has null in all four, and the screen says the question and answer were not recorded
rather than showing an empty box.

The case is `a_pairing_carries_the_question_and_the_answer_that_made_it`: it runs the matcher through
`POST /api/matches/run` and asserts the question holds the post's own words and the candidate it was
offered, the answer is the reply verbatim, the prompt version is `match-v1` and the model is named.
Proved able to fail by writing `asked: None` and a wrong prompt version - it reds on the first
assertion. In the browser: six pairings from one run, each showing "What the model was shown ·
match-v1 · stand-in" with the JSON it was sent and the JSON it returned.

### The dead-control sweep, and the harness that lied three times (2026-12-21)

Every screen walked in a browser with real mouse presses, one press per distinct control, because a
control whose handler is a no-op looks identical to a working one until it is pressed. Eleven screens
and 154 distinct presses over 204 rendered controls (repeats skipped: a table renders the same Actions
button on every row, and pressing the other twenty-four proves nothing the first did not). Login is the
twelfth screen and is not pressed by the harness; it is exercised on every stack start, where the form
posts, answers 302 and sets the session cookie every screen behind it depends on.

**No dead control was found, and that sentence is worth less than it sounds.** The harness called three
live controls dead, each for a different reason, and each was settled by pressing it by hand:

- **View Details** in the raw-messages Actions menu. The menu-item pass used a script click, and Radix
  menu items ignore those, so nothing fired. Pressed with a real mouse it opens the Message Details
  dialog and the page grows by 230 characters. **A script click on a Radix menu item reports nothing,
  and a harness rebuilt that way will believe it.**
- **Rename** in the review queue. It opens an inline edit form, which replaces the row's text with
  controls, so the row's text went 791 to 789 and a "did the text change by 40 characters" test saw
  nothing. A control that reveals a form is not a control that does nothing.
- **Copy Content**. It copies, and the toast it appeared to raise was the session strip's own persistent
  notice, which sits in the same `role=status` list. Counting toasts by length attributes one control's
  message to another.
- Per-row checkboxes were measured against the first checkbox on the page rather than the one pressed,
  so those results are not evidence either.

The positives are the evidence: every Actions item does something when pressed properly - View Details
opens the dialog, Reply refuses with the gateway sentence, Copy says "Content copied to clipboard",
View Group navigates, Reprocess POSTs a reparse and queues, Delete asks before it deletes. `Run the
matcher` fires and refuses honestly with no model configured. `Remove` on a priority DELETEs and says
the medication itself is untouched.

What the sweep did find was three controls that could not act and did not say why, fixed in `59a21fc`:
"Add medication" and "Prioritise" now carry their reason beside them while they are disabled, and the
eight icon-only paging arrows plus the sidebar collapse toggle have accessible names. `/groups` has no
controls of its own at all - twelve and every one is navigation or the collapse button - which is the
same fact as the screen existing and doing nothing, and it stays with the planning conversation.

### Group names that arrive late, and a group nobody named (2026-12-21)

Two defects about a name the shop had and the app threw away or hid. `chat_for` returned an existing
chat row untouched, so a group whose first message arrived with `group_name: ""` - what the gateway
sends before it has cached the name - stayed "Unknown group" on every screen for as long as the row
lived, with the real name in the next delivery. A name that arrives later now fills a name that was
never known, and does not replace one that was; the update carries `and (name is null or trim(name) =
'')` so two deliveries cannot race into the wrong name. Separately, the list of groups behind an offer
or a request skipped chats without a name, so the row read "seen in " and stopped; the group now
travels as an empty string and the two screens render it through `groupLabel`, the same helper the raw
messages table already used.

A group nobody named sorts last on that row now rather than first. The list is ordered by name and an
empty name sorts before Arabic, so the row that knew least about itself sat at the top of the offers
list - the position a reader treats as the most important. `order by (coalesce(c.name, '') = ''), c.name`
puts it at the bottom, and `an_unnamed_group_sorts_after_a_named_one_on_the_same_post` holds it, red-
proved by taking the expression out: the list came back `["","صيدليات الجيزة"]` before and
`["صيدليات الجيزة",""]` after. The groups page needed nothing - it orders by id, newest first, which is
a different question - and `groups_for` was the only place ordering by a chat's name.

`docs/screenshots/offers-unnamed-group.jpg` is the picture: a delivery signed and posted to the running
app, with an empty group name, read into an offer by the stand-in model, and the top row reading
`seen in Unknown group` beside rows that carry the real name. The 19 December capture this replaced was
lost with `/downloads`; this one is in the repository, which is where pictures that matter belong.

### A dropped session is remembered rather than re-probed (2026-12-21)

`session.connected` and `session.disconnected` arrived as webhooks, were classified, logged and answered
2xx with nothing stored. Every screen that wanted the session asked `GET /api/status` on the spot with
an 800 ms timeout, so a shop whose session dropped mid-morning read "connected" until a page reload
happened to fail its probe - while the event that said exactly what happened, with the reason, had
already been received and thrown away.

Now `session_states` holds one row per session id: the last status the gateway reported, the reason it
gave, when, and whether that came from an event or from a probe. `/api/session` answers from that store
when the gateway does not answer, and carries `whatsclaw_reason`, `whatsclaw_since` and
`whatsclaw_source` so a screen can say what happened and how old the fact is instead of implying "now".

Two questions settled inside it:

- **What a probe is still for.** The probe is the present and the store is the record. Where they agree,
  the store's reason and time are shown. Where the probe says `connected` and the store says
  `disconnected`, the probe wins about the present and the stored reason is dropped rather than shown
  against a status it no longer explains: a session that came back without an event is a fact, not a
  contradiction to resolve in favour of the older of the two. A probe that fails changes nothing; it
  cannot, and the store answers with its own age attached.
- **What a probe does not do.** It does not write. The store is what the gateway said, and a probe that
  recorded itself would blur the two sources the row exists to keep apart.

Cases: `a_dropped_session_is_remembered_with_the_reason_the_gateway_gave` end to end through the
webhook and the endpoint, red-proved by deleting the store call - the endpoint then answered
`unreachable` where the event had said `disconnected`; and five cases in `tests/session_state.rs` for
the rule itself, including the disagreement.

The refusal now says why. `replyState` takes the reason the store holds and names it in the reader's
words - `logged_out` becomes "the phone signed out of WhatsApp", and a code this build has never seen is
quoted as the gateway's own word rather than dropped, because a shopkeeper repeating `re_pairing` to
whoever installed the system is more use than "something went wrong". Three cases hold it, red-proved by
emptying the reason before it reaches the sentence.

**The stream, closed as a line rather than built (2026-12-21).** This file said `GET /api/stream` was
the recovery path for events missed while the server was down. It cannot be: the consumer contract's
§6 says the stream has no delivery history, so a stream you were not connected to told you nothing -
a recovery path that only works when you were already listening is a second way to hear what you were
going to hear anyway. The doc line in `docs/rewrite/02-whatsclaw-gap.md` said both things in two
places and is corrected in place. What actually covers a missed delivery is the gateway's retry
ladder and `webhook_inbox`, which makes a retried delivery safe to process twice; what is left
uncovered is a session event the gateway did not retry, and that is what the probe correction below is
for.

**A probe corrects the record, and only with newer evidence.** The earlier ruling - "a probe does not
write" - was right about a probe recording itself on every call, which makes `source` meaningless and
turns a disagreement into a silent overwrite, and too broad as written: a record contradicted by a
newer answer and left alone has chosen to be wrong. `correction()` writes only when the probe answered
and answered something else, with `source = probe` and the old reason dropped because it no longer
explains anything. A failed probe writes nothing; a probe that agrees writes nothing, so a screen
polling every thirty seconds does not turn the row into a log of probes; and staleness is not a
condition at all, because a minute-old fact a probe contradicts is still wrong and a six-hour-old fact
a probe agrees with needs no correction. Four cases, including the one that catches the amendment
quietly reverting to writing on every call.

The strip. `SessionStrip` sits in `DashboardLayout` between the header and the scroll area, so a
dropped session is on every screen rather than only the one that sends replies - the fact is about the
whole shop, and the screen a person happens to be on is not a reason to miss it. It reads the same
`useSession` answer the header already reads, so it costs no request of its own, and it is not
dismissible: a person who dismisses it has not reconnected anything, and the only thing dismissal would
achieve is that the next person to walk in does not know.

Three situations, three sentences, because they need three different people: no session linked at all
(whoever installed it), the gateway not answering (the gateway or the network, explicitly not a setting
in this app), and a session the gateway reported as not connected (the phone, with the reason in words).
A strip that says one sentence for all three teaches a shopkeeper to stop reading it.

Certainty is the other half. The line says how old the fact is - `ageWords` counts in the units a person
would use - and it says "was last heard" when what it reports came from the gateway, "is" only when a
probe answered just now. A disconnect recorded six hours ago reads as six hours old, not as certain
about this minute. It renders nothing until the server has answered, because a strip that treats "no
answer yet" as "not live" flashes a false alarm on every page load, and a warning nobody can trust is
worse than none. `docs/screenshots/session-strip.jpg` is it rendering on /offers after a signed
`session.disconnected` delivery - not a state set by hand.

Also not done: nothing else in the tree shows a dropped session outside the raw messages screen. The header holds the signed-in person and nothing else - on purpose, since the search box and
the notification bell were removed for doing nothing - so there is no app-level notice to hang this on,
and inventing a second mechanism beside the one that does not exist is the wrong way round. The shape
that fits: one strip under the header in `DashboardLayout`, rendered only when the session is not live,
reading the same `useSession` answer the header already reads, carrying the status, the reason in words
and how long ago it was recorded. No button, because there is nothing to press - no screen links a
session - and a button that cannot act is the thing the header's own comment says must not come back.

## Next, in order

1. **Raw messages module** - list, detail, delete (409 behind an offer or a request), re-read and
   the two bulk calls (delete, re-read) are on the contract and wired, and the list narrows by
   search (body, peer, chat) and sorts by time, and every row says whether it has been read
   (`processed`, computed from the reading that exists, never stored) and why a reading failed
   (`reading_error`). The Status column is back, now showing a value the server computed. Still
   done: the list is one raw query (ids, processed, reading_error) joined to the readings through a
   single `READINGS_JOIN` constant, so the filter, the row's flag and the failed-message list read
   one description of "processed". Search, status, date range and sort all narrow in SQL, and
   `/api/messages/failed` answers from the same join. Mark-processed is gone from the api, the two
   hooks, the action bar and the page: a flag derived from a reading has nothing to mark.
   One semantic decided while doing it: a reading that recorded why the model did not answer still
   counts as read when the deterministic reader understood the message - `reading_error` is set only
   when nothing did. The Status column is hidden rather than filled with
   "unknown" until that flag exists.
2. **AI health** - server side done: `GET /api/ai/health` answers `state` (`no_model`, `failing`,
   `idle`, `answering`), whether a model is configured, which one, and the last attempt next to the
   last success, and the page renders exactly that: the state banner, the model and prompt version,
   the last success and the last attempt. The Go bridge's numbers - success rate, circuit breaker,
   retry queue, connection test - are off the page, because no server computes them; if any of them
   is wanted back, it is a fact to build, not a figure to render.
3. **Participants and groups** - tables for the whatsclaw sender and chat, group sync. Done means:
   every message carries its participant and group, and the groups page lists them.
4. **Medication master and aliases** - `master_medications` (name unique, form) and
   `medication_aliases` (alias unique across the table, cascade from its master, so one spelling
   belongs to exactly one medication) are in, with the four procedures on the server and the
   contract: list masters, create one, list a master's aliases, attach an alias. A spelling already
   claimed answers 409 and an unknown master answers 404. What a curator does when two medications
   share a spelling is written down in `docs/rewrite/10-medication-aliases.md`: use a more specific
   spelling, and the design cannot express one string pointing at two medications - that is a product
   decision, not an engineering one. The alias route now has the test that would have caught the
   parameter bug: it asserts the aliases of the master it names and zero for another master, proved
   red by renaming the parameter back. Remaining: the curation panel, which is mounted inside the
   review-queue page and therefore waits for the matches module, and the alias lookup in the parser.
5. **Priority medications** - table plus procedures. Done means: the page adds and removes them.
6. **Weights** - table plus procedures. Done means: the matching score reads stored weights.
7. **Matches** - matching procedures over offers/requests, match reviews, confirm/reject. Done means:
   the matches page and the review queue work on real matches.
8. **Supervision and audit** - done (2026-12-21). The table, the recording and the feed were slice 2j;
   the remaining mutations now record too: `POST /medications` (`medication.created`), `PATCH
   /medications/{id}` (`medication.renamed`, carrying both names), `POST /medications/aliases`
   (`medication.alias_added`, carrying the spelling), `POST /priority-medications` (`priority.added`,
   saying whether it is dated or from the beginning), `DELETE /priority-medications/{id}`
   (`priority.removed`) and `DELETE /messages/{id}` (`message.deleted`, carrying the chat, the
   gateway's id and the first of what it said, because the row is gone afterwards and an id alone
   points at nothing). The `/supervision` page reads this feed, which is the "or goes" branch of the
   line. Corrected while doing it: this item used to name an alias *removal* and a *merge* among the
   mutations; neither exists as a route, so neither was built to match the sentence.
9. **Dashboard stats** - done (2026-12-21). One procedure behind `GET /api/stats` returns every count
   the cards print in a single statement (`server/src/http/handlers/stats.rs`), plus the fourteen-day
   series the chart draws, bucketed by calendar day in the zone the caller names rather than by a SQL
   date function that would be SQLite-only or Postgres-only. Two cases hold it:
   `the_stats_route_counts_what_the_lists_hold` (an empty shop answers zeros, a medication created
   appears in the count) and `the_dashboard_series_covers_fourteen_days_in_the_zone_it_is_given`
   (fourteen buckets, ascending, the last one today in Cairo, every bucket present rather than missing).
   Closed with one gap found and fixed while verifying: the contract's input was `z.object({})`, so
   the app could never send the zone the server was waiting for and every shop's chart was bucketed in
   UTC - a Cairo evening's posts on tomorrow's bar. `useStats` now sends the browser's zone through
   `shopZone()`, which falls back to UTC when the browser will not say, and that fallback has its own
   case.
10. **API auth and serving** - done (2026-12-21). The decision: the SPA is a separate build served by
    Vite (`npm run dev` on :3000, or `vite preview` on :4173), which proxies `/api`, `/login` and
    `/logout` to the server; the server owns the session cookie, renders `/login` itself, and the
    app's own client sends a 401 to `/login?next=` (frontend/src/api/contract.ts). Done means an
    unauthenticated request to `/api/*` is refused, and it is:
    `every_api_route_answers_401_without_a_session` walks the oRPC contract's declared routes and
    asserts 401 on every one, with a guard that the set is not empty. The half that was not done, and
    is now: the server says why it cannot start. Started from the wrong directory, every page
    answered 500 "the view `app` doesn't exist"; an `APP_KEY` of the wrong shape answered "isn't
    valid base64" and then "43 bytes, but AES-256-CBC needs 32", neither naming the variable; a `Host`
    that is not `APP_URL`'s authority answered a bare 400 everywhere but `/up`. `startup::preflight`
    now refuses `serve` with a sentence naming the directory, the variable and the shape, prints the
    host it will answer for, and leaves every other command alone so `key:generate` and `migrate` can
    still be run from wherever the problem was noticed.
11. **Frontend type debt** - closed (2026-12-21), verified rather than worked: `tsc --noEmit` is clean
    on this tree, so the errors this line was about were closed by the matches module as it says, and
    the line was stale rather than open.

## Closed, with what it was

- **The weights and the rule that scored a pair (2026-12-21).** The Done list above carried two slices
  describing a `match_weights` table, a `score()` that added stored weights and clamped them to 100, and
  `GET`/`PATCH /api/weights` for a shop to tune it. None of it is in the tree: no such table in
  `database/migrations`, no such string in `src`, no such function. What decides a pair is the model in
  `services/match_parser.rs`, called from `handlers/matches.rs` `run`, and what is stored is the reason
  it gave in its own words. The claims are corrected here rather than deleted, because a Done list that
  describes work that does not exist is worse than no list: it reads as a record and is not one.
  What the replacement lost, stated so it is a decision rather than an accident: a pair is no longer
  reproducible from the data (the same two posts can be judged differently across runs or model
  versions), there is no number for a reviewer to inspect beyond the model's prose, and a shop can no
  longer tune matching at all - the weights knob went with the rule. What it gained: two spellings of one
  medication can pair without anyone curating them first, and the run's own result says what it skipped
  and what it could not read. If the knob or the number is wanted back, that is a fact to build, not a
  figure to render.

  **Amended 2026-12-21, and again 2026-12-23 for the part that changed.** Two of those three losses were
  answered without bringing the weights back. Reproducibility came from the record: `matches` carries
  the exact question the model was asked, its reply verbatim, the model and a prompt version
  (`match-v1`), and the review queue shows them behind a disclosure - so a pair *is* reproducible from
  the data now, by reading what it was shown and what it said, which is what a shop asks when it wants
  to know why two posts are together. The paragraph above still says otherwise and is kept as written
  because that is what was true when it was written.
  What is still gone, and stays gone by decision: determinism (two runs of the same model are not the
  same function, so no number could have promised it) and the knob (the curated dictionary and the
  priority list stand in for it by changing the input rather than the score).
  And one thing the replacement does not guarantee that the deleted rule did, found while answering
  this and not written down anywhere until now: **nothing refuses a pair whose two sides are different
  medications.** The old rule compared medications, so that mistake was impossible by construction; the
  matcher now offers every open request as a candidate whatever it is for, and the only check on the
  model's answer is that the post it names was among them. A reviewer is the guard, which is the real
  reason the record had to live beside the pairing. Making it a rule again is a decision - refusing a
  cross-medication pair would also refuse the pair the curated dictionary has not learned yet - so it
  is named here rather than built.

- The fast-check property test: the property was right, the generator was wrong. `fc.date()` can
  produce an Invalid Date and `.toISOString()` threw inside the generator, so it failed on roughly
  one run in three. Fixed with `{ noInvalidDate: true }`; six consecutive runs green, whole suite 43.
- The theme harness ran. The dashboard has ONE palette: `:root` in `src/styles.css` is the Deep Night
  theme and `.dark` only repeats it "for compatibility", so light and dark render identically. The
  harness refused to file the same picture twice and, given `--single-palette`, saved one honest
  frame per page (`/downloads/offers.png`, `/downloads/requests.png`). A light mode would need a
  palette that does not exist; that is a design decision for Sabry, not a bug to invent around.

## Facts to build, not figures to render

- A way to configure the model from Settings: the AI Health banner says the AI part needs setting up
  by whoever installed the system, because no screen exists that a pharmacist could use.
- Group membership as its own fact: today the participant and the chat are both on the message, which
  answers "who wrote this, where", not "who is in this group". Half of this is now answered by the
  contract rather than open: a **member count** per group is available (`participant_count`, `null`
  when WhatsApp did not say) and **the members are not** - `GroupInfo` carries no list and `/members`
  is add-and-remove only. So "member counts" and "message counts" can be built, the toggles are ours
  to store, and "who is in this group" cannot be built from the gateway at all.
- ~~A sync with WhatsApp: the groups page's "sync" button asked the Go bridge to list every group on
  the session. whatsclaw's contract has no such call in the revision we hold, so it is not built.~~
  Checked on 21 December against the gateway's own router, and the second sentence was wrong: the call
  exists. `GET /api/groups` takes the session key (`routes.rs:216`) and answers `Vec<GroupInfo>` -
  `{ id, subject, participant_count, kind, parent }`, from `crates/domain/src/groups.rs` - and
  `GET /api/groups/{group_id}` answers the same for one. The consumer contract listed `/api/groups/…`
  in its auth table without documenting the shapes, which is how "no such call" got written here. The
  control itself is gone from the page, so this is not a fix to a dead button: it is a screen that can
  be built, from a call that exists, with a member count and no member list.
- A seeded pharmacy is not clean data: the rows the screenshots show were typed by hand, and a
  medication name in them may be misspelled. Until slice 1o the screen could only add a name, never
  correct one - a typo was permanent. `PATCH /api/medications/{master_medication}` now renames a
  master and keeps its spellings attached; a name another master carries, or a spelling another
  master owns, is refused `409`.
- Promoting a spelling to be a master's canonical name in one click: rename covers it by typing, so
  this is convenience, not a gap. It needs a decision first - whether the spelling it came from stays
  as an alias or is removed as redundant.
- ~~Quantity in the score: the weights table scores the medication and the price, not the quantity.~~
  Checked on 21 December, and there is no weights table to score anything - see the next line. What
  decides a pairing now is the model: `services/match_parser.rs` posts the two posts and asks which
  pair, and stores the reason it gave. The question survives in a different shape, because the model
  already reads the raw text and "20 علبه" is in it: if quantity should move a pairing, the way in is
  to ask the model for it and store what it says, not to add a factor to a table that does not exist.
  The part that stays true is that nothing parses a quantity into a number, so nothing can count or
  compare one.
- ~~A weights screen: the two routes exist and the contract covers them, but nothing renders them
  yet.~~ Checked on 21 December: the routes do not exist either. There is no weights handler in
  `server/src/routes/api.rs` and no `weights.rs` anywhere in the tree, so this is not "nothing renders
  them yet" - it is not built, and there is nothing to render. If a weights screen ever comes back it
  belongs with analytics rather than the matching page, and it would be a decision about where the
  numbers come from now that the model decides, not a screen over an existing table.
- **Decided, 17 December: English throughout for now.** Sabry's ruling, in his words: خليه كله انجليزي
  دلوقتي. So there is no strings layer to build. Arabic drug names, Arabic message text and Arabic
  data stay Arabic - the ruling is about UI words, not data - and the login page moves to English
  because it is the only Arabic screen left and would otherwise switch languages at the door. The
  seven enum-to-screen sites still get fixed, because a raw `pending` is a server code reaching a
  screen with no words around it, which reads as unfinished in any language. The count below is kept
  as the measure of what an Arabic UI would cost, not as a task.
- ~~`current_timestamp` in three more handlers: `curation.rs`, `priority_medications.rs` and
  `weights.rs` write zone-less timestamps.~~ Checked on 21 December, and the line was wrong in three
  ways. There is no `current_timestamp` left anywhere in `server/src` - the only mentions are the
  comments saying why not; `curation.rs` and `priority_medications.rs` bind `laravel::now().timestamp()`
  (curation.rs:134, priority_medications.rs:140); and there is no `weights.rs` in this tree at all, so
  the third site never existed to fix. What is true is narrower and worth keeping: SQLite stores these
  columns as zone-less text ("2026-12-21 11:52:53", UTC), and every read goes through the model's
  timestamp type, which reads that text as UTC and hands the browser `...Z`. So no screen shows a wrong
  time today, and the row that reaches a person carries its zone -
  `a_created_row_hands_the_browser_a_timestamp_with_its_zone` pins that on the wire. What would break
  it is a column or model field that became a plain string, which is what `audit_events` does on
  purpose because it writes the zone into the text itself.
- A strings layer, if the shop ever asks for Arabic. Counted on 17 December
  over the 188 files in `frontend/src` (tests excluded): 480 occurrences of English UI text in JSX and
  in label/placeholder/title/aria-label props, collapsing to 381 distinct strings, plus 171 single-word
  JSX labels ("Matches", "Groups", "Confirm") that the same count picks up separately. The heaviest
  files are the legacy debug-recordings screens (49, 40, 37 and 15 occurrences), then supervision
  (30 and 17), then the rewritten pages.
  The literals are the easy half. ~~Seven places render a server value straight to the screen with no
  words around it - `{match.status}`, `{group.kind}`, `{filters.status}`, `{item.status}` twice,
  `{step.status}` and `{data.last_success.source}`.~~ Checked on 21 December: all seven are gone from
  `frontend/src`. What remains is two places that put a status inside an English sentence -
  `lib/reply-state.ts:75` and `lib/session-notice.ts:98`, "The WhatsApp session is disconnected, so
  nothing can be sent" - and those read as words rather than as codes, so they are not the same defect
  and do not need fixing in English. They would still need the mapping if the UI ever moved to Arabic,
  which is the only thing this line is now counting.
- Urgency itself, if the shop wants an Urgent column back: nothing computes it, which is why the column
  is gone rather than empty. The same is true of a participant and group column on those rows - the
  message behind an offer knows its chat, but the offer row does not carry it yet.
- A smaller tree to hand over. ~~`assets/` is 21 MB of 34 marketing PNGs, and with history `.git` is
  30 MB.~~ Checked on 21 December: the images left the tree in `d47a680` ("chore(assets): remove the
  old tree's marketing images"), and `assets/` is now 408 KB holding `logo.png` alone. The history
  still carries them - `.git` is 41 MB, pack 25.84 MiB - so the conclusion did not change, its cause
  moved: a full bundle is still ~25 MB and still cannot be attached, and the answer is still a shallow
  bundle of `develop` rather than anything left to delete.

## Next command

`cd frontend && npx tsc --noEmit && npx vitest run && npx vite build`, and `cd server && cargo fmt
--check && cargo clippy --all-targets -- -D warnings && cargo test`. The eleven items under "Next, in
order" are all closed; what is left in this file is under "Facts to build, not figures to render" and
"Closed, with what it was", neither of which is a work item until the shop asks for it.
