//! A shop's worth of data, for looking at the app rather than for shipping it.
//!
//! Run it explicitly: `cargo run -- db:seed demo`. It is not the default seeder, and it writes into
//! whatever database `DATABASE_URL` names, so it is for a development database only. Every row here
//! is data a pharmacy could plausibly have: two medications with the spellings they arrive as,
//! eleven posts, and enough active offers and requests that running the matcher leaves several
//! pairings for a person to decide. Two priorities, one dated and one that says it was always one.
//!
//! No pairings and no decisions are seeded, which this doc claimed for a while and did not do: a
//! seeded match would make the matches, review queue, supervision and audit screens look populated
//! before anyone had decided anything, and the audit feed's whole point is that it holds decisions
//! people made. Running the matcher is what fills them, from the matches page.
use laravel::db::AssertSqlSafe;
use laravel::db::seeder;
use laravel::db::transaction;

#[seeder(without_events)]
pub async fn demo() -> laravel::Result<()> {
    transaction(async |tx| {
        // A sender and the chat the messages came from, so raw messages, groups and the reply action
        // all have somebody attached to them.
        tx.query(AssertSqlSafe("insert into participants (id, jid, number, name, created_at, updated_at) values (1, '201000000001@s.whatsapp.net', '201000000001', 'صيدلية النور', current_timestamp, current_timestamp) on conflict do nothing".to_owned())).statement().await?;

        tx.query(AssertSqlSafe("insert into chats (id, jid, kind, name, created_at, updated_at) values (1, '201000000001-1600000000@g.us', 'group', 'تداول الأدوية - الجيزة', current_timestamp, current_timestamp) on conflict do nothing".to_owned())).statement().await?;

        // One participant row per pharmacy that posts, because a reply needs an address: the raw list
        // answers "can this be replied to" from the message's sender JID, and a seed whose messages
        // carry only a number made every dev row refuse with "not a WhatsApp address" before the
        // session check was ever reached. That is not a shop's data, it is a shape the gateway never
        // sends, and it made the reply path impossible to exercise without inventing a fixture.
        for (id, number, name) in [
            (2, "201000000002", "صيدلية الشفاء"),
            (3, "201000000003", "صيدلية الرحمة"),
            (4, "201000000004", "صيدلية الأمل"),
            (5, "201000000005", "صيدلية النيل"),
            (6, "201000000006", "صيدلية الفجر"),
            (7, "201000000007", "صيدلية السلام"),
        ] {
            tx.query(AssertSqlSafe(format!(
                "insert into participants (id, jid, number, name, created_at, updated_at) values \
                 ({id}, '{number}@s.whatsapp.net', '{number}', '{name}', current_timestamp, \
                 current_timestamp) on conflict do nothing"
            )))
            .statement()
            .await?;
        }

        // Two medications and the spelling one of them arrives as.
        tx.query(AssertSqlSafe("insert into master_medications (id, name, form, created_at, updated_at) values (1, 'اوجمنتين', 'اقراص', current_timestamp, current_timestamp) on conflict do nothing".to_owned())).statement().await?;
        tx.query(AssertSqlSafe("insert into master_medications (id, name, form, created_at, updated_at) values (2, 'لوسك', 'كبسول', current_timestamp, current_timestamp) on conflict do nothing".to_owned())).statement().await?;
        tx.query(AssertSqlSafe("insert into medication_aliases (id, alias, master_medication_id, created_at, updated_at) values (1, 'اوجمنتين 1جم', 1, current_timestamp, current_timestamp) on conflict do nothing".to_owned())).statement().await?;

        // Eleven posts: five offers and six requests, with the statuses a shop actually accumulates.
        // The first five carry the statuses; the six after them are open on both sides, which is what
        // gives the matcher something to pair and a reviewer something to decide.
        let posts = [
            "insert into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (10, 'demo-m10', 'in', 'صيدلية النور', 'تداول الأدوية - الجيزة', 'صيدلية النور', '201000000001', 'تداول الأدوية - الجيزة', 'text', 'عندي اوجمنتين 1جم - 20 علبه - 95', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (11, 'demo-m11', 'in', 'صيدلية الشفاء', 'تداول الأدوية - الجيزة', 'صيدلية الشفاء', '201000000002', 'تداول الأدوية - الجيزة', 'text', 'محتاج اوجمنتين - 5 علب - حتى 100', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (12, 'demo-m12', 'in', 'صيدلية الرحمة', 'تداول الأدوية - الجيزة', 'صيدلية الرحمة', '201000000003', 'تداول الأدوية - الجيزة', 'text', 'لوسك 20 - 12 علبه - 60', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (13, 'demo-m13', 'in', 'صيدلية الأمل', 'تداول الأدوية - الجيزة', 'صيدلية الأمل', '201000000004', 'تداول الأدوية - الجيزة', 'text', 'مطلوب لوسك كبسول - 30 علبه - حتى 70', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (14, 'demo-m14', 'in', 'صيدلية النيل', 'تداول الأدوية - الجيزة', 'صيدلية النيل', '201000000005', 'تداول الأدوية - الجيزة', 'text', 'اوجمنتين 1جم متاح - 8 علب - 110', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (15, 'demo-m15', 'in', 'صيدلية الفجر', 'تداول الأدوية - الجيزة', 'صيدلية الفجر', '201000000006', 'تداول الأدوية - الجيزة', 'text', 'عندي اوجمنتين 1جم - 15 علبه - 90', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (16, 'demo-m16', 'in', 'صيدلية السلام', 'تداول الأدوية - الجيزة', 'صيدلية السلام', '201000000007', 'تداول الأدوية - الجيزة', 'text', 'محتاج اوجمنتين 1جم - 10 علب - حتى 95', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (17, 'demo-m17', 'in', 'صيدلية الرحمة', 'تداول الأدوية - الجيزة', 'صيدلية الرحمة', '201000000003', 'تداول الأدوية - الجيزة', 'text', 'عندي لوسك كبسول - 20 علبه - 65', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (18, 'demo-m18', 'in', 'صيدلية الأمل', 'تداول الأدوية - الجيزة', 'صيدلية الأمل', '201000000004', 'تداول الأدوية - الجيزة', 'text', 'مطلوب اوجمنتين - 6 علب - حتى 100', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (19, 'demo-m19', 'in', 'صيدلية النيل', 'تداول الأدوية - الجيزة', 'صيدلية النيل', '201000000005', 'تداول الأدوية - الجيزة', 'text', 'مطلوب لوسك - 10 علب - حتى 70', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (20, 'demo-m20', 'in', 'صيدلية الشفاء', 'تداول الأدوية - الجيزة', 'صيدلية الشفاء', '201000000002', 'تداول الأدوية - الجيزة', 'text', 'مطلوب لوسك كبسول - 5 علب - حتى 68', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp) on conflict do nothing",
        ];

        for sql in posts {
            tx.query(AssertSqlSafe(sql.to_owned())).statement().await?;
        }

        // The posts above are written the way a shop reads them; this pass gives them the shape the
        // gateway sends, which is the shape the app's own webhook writes: a group chat whose peer is
        // the group's JID, and each post carrying its sender's own JID and the participant row for
        // that number. Without it the sender is a display name in a column that is meant to hold an
        // address, and no dev post can be replied to.
        tx.query(AssertSqlSafe(
            "update messages set sender_jid = sender_number || '@s.whatsapp.net', \
             peer = '120363000000000000@g.us', chat = 'group' where external_id like 'demo-m%'"
                .to_owned(),
        ))
        .statement()
        .await?;

        tx.query(AssertSqlSafe(
            "update messages set participant_id = (select p.id from participants p where \
             p.number = messages.sender_number) where external_id like 'demo-m%'"
                .to_owned(),
        ))
        .statement()
        .await?;

        // The readings behind the posts, so the list does not call them unread.
        //
        // The five whose post text states a quantity state it here too, with the words it came from.
        // A seed whose reading denies a quantity its own message states is demo data that lies: the
        // screen then shows "not stated" under a post that plainly says 20 علبه.
        let readings = [
            "insert into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, concentration, quantity, unit, quantity_text, confidence, created_at, updated_at) values (10, 10, 'model', 'demo', 'v1', 'offer', 'اوجمنتين','1جم', '20', 'علبه', '20 علبه', 92, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, concentration, confidence, created_at, updated_at) values (11, 11, 'model', 'demo', 'v1', 'request', 'اوجمنتين',NULL, 88, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, concentration, quantity, unit, quantity_text, confidence, created_at, updated_at) values (12, 12, 'model', 'demo', 'v1', 'offer', 'لوسك',NULL, '12', 'علبه', '12 علبه', 81, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, concentration, quantity, unit, quantity_text, confidence, created_at, updated_at) values (13, 13, 'model', 'demo', 'v1', 'request', 'لوسك كبسول',NULL, '30', 'علبه', '30 علبه', 79, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, concentration, confidence, created_at, updated_at) values (14, 14, 'model', 'demo', 'v1', 'offer', 'اوجمنتين','1جم', 90, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, concentration, quantity, unit, quantity_text, confidence, created_at, updated_at) values (15, 15, 'model', 'demo', 'v1', 'offer', 'اوجمنتين','1جم', '15', 'علبه', '15 علبه', 86, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, concentration, confidence, created_at, updated_at) values (16, 16, 'model', 'demo', 'v1', 'request', 'اوجمنتين','1جم', 84, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, concentration, quantity, unit, quantity_text, confidence, created_at, updated_at) values (17, 17, 'model', 'demo', 'v1', 'offer', 'لوسك كبسول',NULL, '20', 'علبه', '20 علبه', 77, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, concentration, confidence, created_at, updated_at) values (18, 18, 'model', 'demo', 'v1', 'request', 'اوجمنتين',NULL, 83, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, concentration, confidence, created_at, updated_at) values (19, 19, 'model', 'demo', 'v1', 'request', 'لوسك',NULL, 88, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, concentration, confidence, created_at, updated_at) values (20, 20, 'model', 'demo', 'v1', 'request', 'لوسك كبسول',NULL, 82, current_timestamp, current_timestamp) on conflict do nothing",
        ];

        for sql in readings {
            tx.query(AssertSqlSafe(sql.to_owned())).statement().await?;
        }

        // Five offers and six requests. One of each is already matched, one offer has expired, and one
        // request was withdrawn - the statuses the chips offer, not eleven rows that all say active.
        // The rest are open, which is what the matcher pairs.
        let rows = [
            "insert into offers (id, message_id, medication_name, concentration, status, confidence, reading_id, created_at, updated_at) values (10, 10, 'اوجمنتين','1جم', 'matched', 92, 10, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into offers (id, message_id, medication_name, concentration, status, confidence, reading_id, created_at, updated_at) values (12, 12, 'لوسك',NULL, 'active', 81, 12, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into offers (id, message_id, medication_name, concentration, status, confidence, reading_id, created_at, updated_at) values (14, 14, 'اوجمنتين','1جم', 'expired', 90, 14, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into requests (id, message_id, medication_name, concentration, status, confidence, reading_id, created_at, updated_at) values (11, 11, 'اوجمنتين',NULL, 'matched', 88, 11, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into requests (id, message_id, medication_name, concentration, status, confidence, reading_id, created_at, updated_at) values (13, 13, 'لوسك كبسول',NULL, 'withdrawn', 79, 13, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into offers (id, message_id, medication_name, concentration, status, confidence, reading_id, created_at, updated_at) values (15, 15, 'اوجمنتين','1جم', 'active', 86, 15, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into offers (id, message_id, medication_name, concentration, status, confidence, reading_id, created_at, updated_at) values (17, 17, 'لوسك كبسول',NULL, 'active', 77, 17, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into requests (id, message_id, medication_name, concentration, status, confidence, reading_id, created_at, updated_at) values (16, 16, 'اوجمنتين','1جم', 'active', 84, 16, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into requests (id, message_id, medication_name, concentration, status, confidence, reading_id, created_at, updated_at) values (18, 18, 'اوجمنتين',NULL, 'active', 83, 18, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into requests (id, message_id, medication_name, concentration, status, confidence, reading_id, created_at, updated_at) values (19, 19, 'لوسك',NULL, 'active', 88, 19, current_timestamp, current_timestamp) on conflict do nothing",
            "insert into requests (id, message_id, medication_name, concentration, status, confidence, reading_id, created_at, updated_at) values (20, 20, 'لوسك كبسول',NULL, 'active', 82, 20, current_timestamp, current_timestamp) on conflict do nothing",
        ];

        for sql in rows {
            tx.query(AssertSqlSafe(sql.to_owned())).statement().await?;
        }

        // No pairings are seeded, and no decisions either. The matcher pairs the open rows when it is
        // run from the matches page, and the reviewer decides them through the review form - so the
        // audit feed on a freshly seeded database is empty, and every line it later holds is a
        // decision a person actually made. A seeded decision would put a name on an audit row for
        // something nobody did.

        // One priority dated, one from the beginning.
        tx.query(AssertSqlSafe("insert into priority_medications (id, master_medication_id, active_from, created_at, updated_at) values (10, 1, '2026-12-01T00:00:00Z', current_timestamp, current_timestamp) on conflict do nothing".to_owned())).statement().await?;
        tx.query(AssertSqlSafe("insert into priority_medications (id, master_medication_id, active_from, created_at, updated_at) values (11, 2, null, current_timestamp, current_timestamp) on conflict do nothing".to_owned())).statement().await?;

        Ok(())
    })
    .await
}
