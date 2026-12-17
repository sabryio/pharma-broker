//! A shop's worth of data, for looking at the app rather than for shipping it.
//!
//! Run it explicitly: `cargo run -- db:seed demo`. It is not the default seeder, and it writes into
//! whatever database `DATABASE_URL` names, so it is for a development database only. Every row here
//! is data a pharmacy could plausibly have: two medications with the spellings they arrive as,
//! eleven posts, one pairing already confirmed with a note, and enough active offers and requests
//! that running the matcher leaves several pairings for a person to decide. Two priorities, one
//! dated and one that says it was always one.
use laravel::db::AssertSqlSafe;
use laravel::db::seeder;
use laravel::db::transaction;

#[seeder(without_events)]
pub async fn demo() -> laravel::Result<()> {
    transaction(async |tx| {
        // A sender and the chat the messages came from, so raw messages, groups and the reply action
        // all have somebody attached to them.
        tx.query(AssertSqlSafe("insert or ignore into participants (id, jid, number, name, created_at, updated_at) values (1, '201000000001@s.whatsapp.net', '201000000001', 'صيدلية النور', current_timestamp, current_timestamp)".to_owned())).statement().await?;

        tx.query(AssertSqlSafe("insert or ignore into chats (id, jid, kind, name, created_at, updated_at) values (1, '201000000001-1600000000@g.us', 'group', 'تداول الأدوية - الجيزة', current_timestamp, current_timestamp)".to_owned())).statement().await?;

        // Two medications and the spelling one of them arrives as.
        tx.query(AssertSqlSafe("insert or ignore into master_medications (id, name, form, created_at, updated_at) values (1, 'اوجمنتين', 'اقراص', current_timestamp, current_timestamp)".to_owned())).statement().await?;
        tx.query(AssertSqlSafe("insert or ignore into master_medications (id, name, form, created_at, updated_at) values (2, 'لوسك', 'كبسول', current_timestamp, current_timestamp)".to_owned())).statement().await?;
        tx.query(AssertSqlSafe("insert or ignore into medication_aliases (id, alias, master_medication_id, created_at, updated_at) values (1, 'اوجمنتين 1جم', 1, current_timestamp, current_timestamp)".to_owned())).statement().await?;

        // Eleven posts: five offers and six requests, with the statuses a shop actually accumulates.
        // The first five carry the statuses; the six after them are open on both sides, which is what
        // gives the matcher something to pair and a reviewer something to decide.
        let posts = [
            "insert or ignore into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (10, 'demo-m10', 'in', 'صيدلية النور', 'تداول الأدوية - الجيزة', 'صيدلية النور', '201000000001', 'تداول الأدوية - الجيزة', 'text', 'عندي اوجمنتين 1جم - 20 علبه - 95', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp)",
            "insert or ignore into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (11, 'demo-m11', 'in', 'صيدلية الشفاء', 'تداول الأدوية - الجيزة', 'صيدلية الشفاء', '201000000002', 'تداول الأدوية - الجيزة', 'text', 'محتاج اوجمنتين - 5 علب - حتى 100', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp)",
            "insert or ignore into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (12, 'demo-m12', 'in', 'صيدلية الرحمة', 'تداول الأدوية - الجيزة', 'صيدلية الرحمة', '201000000003', 'تداول الأدوية - الجيزة', 'text', 'لوسك 20 - 12 علبه - 60', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp)",
            "insert or ignore into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (13, 'demo-m13', 'in', 'صيدلية الأمل', 'تداول الأدوية - الجيزة', 'صيدلية الأمل', '201000000004', 'تداول الأدوية - الجيزة', 'text', 'مطلوب لوسك كبسول - 30 علبه - حتى 70', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp)",
            "insert or ignore into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (14, 'demo-m14', 'in', 'صيدلية النيل', 'تداول الأدوية - الجيزة', 'صيدلية النيل', '201000000005', 'تداول الأدوية - الجيزة', 'text', 'اوجمنتين 1جم متاح - 8 علب - 110', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp)",
            "insert or ignore into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (15, 'demo-m15', 'in', 'صيدلية الفجر', 'تداول الأدوية - الجيزة', 'صيدلية الفجر', '201000000006', 'تداول الأدوية - الجيزة', 'text', 'عندي اوجمنتين 1جم - 15 علبه - 90', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp)",
            "insert or ignore into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (16, 'demo-m16', 'in', 'صيدلية السلام', 'تداول الأدوية - الجيزة', 'صيدلية السلام', '201000000007', 'تداول الأدوية - الجيزة', 'text', 'محتاج اوجمنتين 1جم - 10 علب - حتى 95', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp)",
            "insert or ignore into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (17, 'demo-m17', 'in', 'صيدلية الرحمة', 'تداول الأدوية - الجيزة', 'صيدلية الرحمة', '201000000003', 'تداول الأدوية - الجيزة', 'text', 'عندي لوسك كبسول - 20 علبه - 65', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp)",
            "insert or ignore into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (18, 'demo-m18', 'in', 'صيدلية الأمل', 'تداول الأدوية - الجيزة', 'صيدلية الأمل', '201000000004', 'تداول الأدوية - الجيزة', 'text', 'مطلوب اوجمنتين - 6 علب - حتى 100', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp)",
            "insert or ignore into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (19, 'demo-m19', 'in', 'صيدلية النيل', 'تداول الأدوية - الجيزة', 'صيدلية النيل', '201000000005', 'تداول الأدوية - الجيزة', 'text', 'مطلوب لوسك - 10 علب - حتى 70', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp)",
            "insert or ignore into messages (id, external_id, direction, peer, chat, sender, sender_number, group_name, kind, body, state, participant_id, chat_id, sent_at, created_at, updated_at) values (20, 'demo-m20', 'in', 'صيدلية الشفاء', 'تداول الأدوية - الجيزة', 'صيدلية الشفاء', '201000000002', 'تداول الأدوية - الجيزة', 'text', 'مطلوب لوسك كبسول - 5 علب - حتى 68', 'received', 1, 1, current_timestamp, current_timestamp, current_timestamp)",
        ];

        for sql in posts {
            tx.query(AssertSqlSafe(sql.to_owned())).statement().await?;
        }

        // The readings behind the posts, so the list does not call them unread.
        let readings = [
            "insert or ignore into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, quantity, price, confidence, created_at, updated_at) values (10, 10, 'fallback', 'demo', 'v1', 'offer', 'اوجمنتين 1جم', '20 علبه', '95', 92, current_timestamp, current_timestamp)",
            "insert or ignore into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, quantity, price, confidence, created_at, updated_at) values (11, 11, 'fallback', 'demo', 'v1', 'request', 'اوجمنتين', '5 علب', '100', 88, current_timestamp, current_timestamp)",
            "insert or ignore into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, quantity, price, confidence, created_at, updated_at) values (12, 12, 'fallback', 'demo', 'v1', 'offer', 'لوسك', '12 علبه', '60', 81, current_timestamp, current_timestamp)",
            "insert or ignore into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, quantity, price, confidence, created_at, updated_at) values (13, 13, 'fallback', 'demo', 'v1', 'request', 'لوسك كبسول', '30 علبه', '70', 79, current_timestamp, current_timestamp)",
            "insert or ignore into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, quantity, price, confidence, created_at, updated_at) values (14, 14, 'fallback', 'demo', 'v1', 'offer', 'اوجمنتين 1جم', '8 علب', '110', 90, current_timestamp, current_timestamp)",
            "insert or ignore into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, quantity, price, confidence, created_at, updated_at) values (15, 15, 'fallback', 'demo', 'v1', 'offer', 'اوجمنتين 1جم', '15 علبه', '90', 86, current_timestamp, current_timestamp)",
            "insert or ignore into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, quantity, price, confidence, created_at, updated_at) values (16, 16, 'fallback', 'demo', 'v1', 'request', 'اوجمنتين 1جم', '10 علب', '95', 84, current_timestamp, current_timestamp)",
            "insert or ignore into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, quantity, price, confidence, created_at, updated_at) values (17, 17, 'fallback', 'demo', 'v1', 'offer', 'لوسك كبسول', '20 علبه', '65', 77, current_timestamp, current_timestamp)",
            "insert or ignore into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, quantity, price, confidence, created_at, updated_at) values (18, 18, 'fallback', 'demo', 'v1', 'request', 'اوجمنتين', '6 علب', '100', 83, current_timestamp, current_timestamp)",
            "insert or ignore into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, quantity, price, confidence, created_at, updated_at) values (19, 19, 'fallback', 'demo', 'v1', 'request', 'لوسك', '10 علب', '70', 88, current_timestamp, current_timestamp)",
            "insert or ignore into message_readings (id, message_id, source, model, prompt_version, kind, medication_name, quantity, price, confidence, created_at, updated_at) values (20, 20, 'fallback', 'demo', 'v1', 'request', 'لوسك كبسول', '5 علب', '68', 82, current_timestamp, current_timestamp)",
        ];

        for sql in readings {
            tx.query(AssertSqlSafe(sql.to_owned())).statement().await?;
        }

        // Five offers and six requests. One of each is already matched, one offer has expired, and one
        // request was withdrawn - the statuses the chips offer, not eleven rows that all say active.
        // The rest are open, which is what the matcher pairs.
        let rows = [
            "insert or ignore into offers (id, message_id, medication_name, quantity, price, status, confidence, reading_id, created_at, updated_at) values (10, 10, 'اوجمنتين 1جم', '20 علبه', '95', 'matched', 92, 10, current_timestamp, current_timestamp)",
            "insert or ignore into offers (id, message_id, medication_name, quantity, price, status, confidence, reading_id, created_at, updated_at) values (12, 12, 'لوسك', '12 علبه', '60', 'active', 81, 12, current_timestamp, current_timestamp)",
            "insert or ignore into offers (id, message_id, medication_name, quantity, price, status, confidence, reading_id, created_at, updated_at) values (14, 14, 'اوجمنتين 1جم', '8 علب', '110', 'expired', 90, 14, current_timestamp, current_timestamp)",
            "insert or ignore into requests (id, message_id, medication_name, quantity, target_price, status, confidence, reading_id, created_at, updated_at) values (11, 11, 'اوجمنتين', '5 علب', '100', 'matched', 88, 11, current_timestamp, current_timestamp)",
            "insert or ignore into requests (id, message_id, medication_name, quantity, target_price, status, confidence, reading_id, created_at, updated_at) values (13, 13, 'لوسك كبسول', '30 علبه', '70', 'withdrawn', 79, 13, current_timestamp, current_timestamp)",
            "insert or ignore into offers (id, message_id, medication_name, quantity, price, status, confidence, reading_id, created_at, updated_at) values (15, 15, 'اوجمنتين 1جم', '15 علبه', '90', 'active', 86, 15, current_timestamp, current_timestamp)",
            "insert or ignore into offers (id, message_id, medication_name, quantity, price, status, confidence, reading_id, created_at, updated_at) values (17, 17, 'لوسك كبسول', '20 علبه', '65', 'active', 77, 17, current_timestamp, current_timestamp)",
            "insert or ignore into requests (id, message_id, medication_name, quantity, target_price, status, confidence, reading_id, created_at, updated_at) values (16, 16, 'اوجمنتين 1جم', '10 علب', '95', 'active', 84, 16, current_timestamp, current_timestamp)",
            "insert or ignore into requests (id, message_id, medication_name, quantity, target_price, status, confidence, reading_id, created_at, updated_at) values (18, 18, 'اوجمنتين', '6 علب', '100', 'active', 83, 18, current_timestamp, current_timestamp)",
            "insert or ignore into requests (id, message_id, medication_name, quantity, target_price, status, confidence, reading_id, created_at, updated_at) values (19, 19, 'لوسك', '10 علب', '70', 'active', 88, 19, current_timestamp, current_timestamp)",
            "insert or ignore into requests (id, message_id, medication_name, quantity, target_price, status, confidence, reading_id, created_at, updated_at) values (20, 20, 'لوسك كبسول', '5 علب', '68', 'active', 82, 20, current_timestamp, current_timestamp)",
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
        tx.query(AssertSqlSafe("insert or ignore into priority_medications (id, master_medication_id, active_from, created_at, updated_at) values (10, 1, '2026-12-01T00:00:00Z', current_timestamp, current_timestamp)".to_owned())).statement().await?;
        tx.query(AssertSqlSafe("insert or ignore into priority_medications (id, master_medication_id, active_from, created_at, updated_at) values (11, 2, null, current_timestamp, current_timestamp)".to_owned())).statement().await?;

        Ok(())
    })
    .await
}
