<div dir="rtl">

<p align="center">
  <img src="assets/logo.png" alt="شعار فارما بروكر" width="200"/>
</p>

<h1 align="center">🏥 فارما بروكر</h1>

<p align="center">
  <strong>🌍 تداول الأدوية في مجموعات واتساب المصرية، مقروء ومرتّب لك</strong>
</p>

<p align="center">
  <em>الصيادلة ينشرون ما عندهم وما يحتاجونه في مجموعات الواتساب. فارما بروكر يقرأ هذه المنشورات ويضع الطرفين أمام شخص واحد ليقرر.</em>
</p>

<p align="center">
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/Rust-1.99+-DEA584?style=flat-square&logo=rust&logoColor=white" alt="Rust"></a>
  <a href="https://react.dev"><img src="https://img.shields.io/badge/React-19-149ECA?style=flat-square&logo=react&logoColor=white" alt="React"></a>
  <a href="https://www.postgresql.org"><img src="https://img.shields.io/badge/PostgreSQL-17-336791?style=flat-square&logo=postgresql&logoColor=white" alt="PostgreSQL"></a>
  <a href="https://www.sqlite.org"><img src="https://img.shields.io/badge/SQLite-dev%20box-003B57?style=flat-square&logo=sqlite&logoColor=white" alt="SQLite"></a>
  <a href="server/LICENSE.md"><img src="https://img.shields.io/badge/الرخصة-MIT-green?style=flat-square" alt="License"></a>
</p>

<p align="center">
  <a href="#-الشاشات">الشاشات</a> •
  <a href="#-البنية">البنية</a> •
  <a href="#-رحلة-الرسالة-الواحدة">خط المعالجة</a> •
  <a href="#-المطابقة">المطابقة</a> •
  <a href="#-تشغيله">التشغيل</a> •
  <a href="#-واجهة-http">API</a>
</p>

## قبل وضع هذا على شبكة

الـ API خلف جلسة: كل مسار تحت `/api` يرد `401` بدون تسجيل دخول، والـ webhook الخاص بـ whatsclaw محمي بتوقيع HMAC خاص به. ثلاثة أشياء يجب أن يضبطها النشر:

- **التطبيق نفسه يجب أن يرى `https`**، لا أن يقف فقط خلف وكيل ينهي TLS. علم `Secure` على كوكي الجلسة يأتي من مخطط العنوان الذي يراه التطبيق، فإذا كان خلف وكيل يمرر HTTP عاديًا خرج الكوكي بدون `Secure` على موقع يعمل بـ TLS.
- `APP_KEY` و `WHATSCLAW_SESSION_KEY` يأتيان من البيئة، لا من الشجرة.
- أول مستخدم يُنشأ بـ `cargo run -- user:create --name "..." --email "..."`، ويقرأ كلمة السر من `PHARMA_USER_PASSWORD` حتى لا تدخل سجل أوامر ولا قائمة عمليات.

## تسليم المستودع

حزمة `git bundle` كاملة حوالي 25 ميجا، أكثر مما تقبله معظم أدوات المحادثة، لأن التاريخ ما زال يحمل صور التسويق التي لم تعد الشجرة تحتويها. الشجرة وحدها صغيرة: `git archive --format=tar.gz develop` حوالي 2 ميجا. سلّم الأرشيف إلا إذا كان التاريخ نفسه هو المطلوب.

---

## 📖 ما هذا

صيدلية في مصر تشتري وتبيع مخزونها في مجموعات واتساب. المنشورات قصيرة وغير منظمة: اسم دواء بالعربي، أحيانًا مكتوب بخطأ إملائي، وكمية، وسعر، و«متاح» للعرض أو «مطلوب» للطلب. لا شيء فيها منظم.

فارما بروكر يقف خلف هذه المجموعات. جلسة واتساب مرتبطة تسلّمه كل منشور، ونموذج يقرأ كل منشور إلى عرض أو طلب، وتمريرة ثانية تسأل النموذج أي المنشورات المفتوحة تنتمي لبعضها ولماذا. الصيدلي يرى الشاشة بالأزواج المقترحة ويؤكد أو يرفض كل زوج. لا شيء يُقرَّر بدلًا عنه، وكل قرار يُسجَّل مع صاحبه.

قاعدتان تشكّلان الكود:

- **النموذج هو القارئ الوحيد.** لا يوجد محرك قواعد يستخرج اسمًا وتركيزًا من النص بجانبه. المنشور الذي لا يستطيع النموذج قراءته هو قراءة فاشلة عليها خطؤها، وليس تخمينًا في ثوب قراءة.
- **المنشور يُقرأ مرة واحدة.** إعادة تسليم، أو إعادة قراءة، أو عملية مسح تلتقط صفًا ماتت محاولته الأولى في منتصفها، لا يجوز أن تكتب قراءة ثانية ولا عرضًا ثانيًا، لأن التكرار صف حقيقي في بيانات الصيدلية عليه أن يشرحه أحد بعد ذلك.

التطبيق هو `server/` (Rust، واجهة JSON محمية بالجلسة، صندوق وارد للـ webhooks، وظائف طابور) و `frontend/` (واجهة React). أما `bridge/` و `core/` فهما الشجرة الأصلية بـ Go و Rust، ما زالت في المستودع ولم تعد ما يُشغَّل؛ انظر [الشجرة الأصلية](#-الشجرة-الأصلية).

---

## 🖼️ الشاشات

كل شاشة بالأسفل صورة حقيقية من هذه الشجرة: الواجهة مبنية بـ `npm run build`، تُقدَّم عبر `vite preview`، بعد تسجيل الدخول، على قاعدة البيانات التجريبية (`cargo run -- db:seed demo`) وفيها 5 عروض و6 طلبات و11 رسالة. ألوان التطبيق داكنة، فالصور داكنة. واجهة التطبيق إنجليزية ومن اليسار لليمين؛ بيانات الصيدلية عربية وتظهر من اليمين لليسار داخل خلاياها.

### لوحة المتابعة

![لوحة المتابعة: خمسة عروض وستة طلبات ولا مطابقات بعد](docs/screenshots/dashboard.jpg)

كل رقم هنا محسوب من نفس الجداول التي تقرأها القوائم. العروض والطلبات المسجلة، والمطابقات المنتظرة لشخص، وكم رسالة مخزنة لم تُقرأ بعد.

### العروض

![العروض: خمسة عروض بدوائها وحالتها](docs/screenshots/offers.jpg)

جهة البيع. كل صف منشور قرأه النموذج كعرض، مع الدواء كما كُتب والمجموعات التي ظهر فيها. «see the pairs» يفتح المطابقات التي يشارك فيها هذا العرض.

### الطلبات

![الطلبات: ستة طلبات بدوائها وحالتها](docs/screenshots/requests.jpg)

جهة الشراء بالطريقة نفسها: ما تحتاجه الصيدلية، وحالته، والأزواج التي ينتمي إليها.

### المطابقات

![المطابقات: الحالة الفارغة قبل تشغيل المطابق](docs/screenshots/matches.jpg)

الشاشة فارغة حتى يعمل المطابق، وتقول ذلك بدلًا من جدول فارغ. تشغيله يحتاج نموذجًا: الزوج هو إجابة النموذج، وبدون نموذج مضبوط لا يوجد ما يُعرض. قاعدة البيانات التجريبية تُزرع بلا مطابقات بشكل مقصود، فهذا شكل التثبيت الجديد.

### قائمة المراجعة

![قائمة المراجعة: لا شيء ينتظر، وإملاءات الأدوية](docs/screenshots/review-queue.jpg)

حيث يؤكد الصيدلي الزوج المقترح أو يرفضه. وأسفلها الإملاءات التي يأتي بها كل دواء، وهي الطريقة التي يصبح بها اسمان لدواء واحد دواءً واحدًا.

### الرسائل الخام

![الرسائل الخام: أحد عشر منشورًا مخزنًا بالعربي وحالتها](docs/screenshots/raw-messages.jpg)

كل منشور كما وصل، مع مجموعته ومرسله وكم عنصرًا أنتج وهل قُرئ. «Fix Failed» للمنشورات التي فشلت قراءتها.

### المجموعات

![المجموعات: المجموعة الوحيدة التي تقرأها الجلسة](docs/screenshots/groups.jpg)

المحادثات التي يقرأها هذا التثبيت. أي مجموعة ليست هنا لا تُقرأ.

### أدوية الأولوية

![أدوية الأولوية: دواءان يُتابعان أولًا](docs/screenshots/priority-medications.jpg)

الأدوية التي تهم الصيدلية أولًا. الأولوية بلا تاريخ تعني أنها كانت كذلك من البداية، لا أن اليوم هو بدايتها.

### الإشراف على الذكاء الاصطناعي

![الإشراف: لا قرارات بعد، مع العدادات](docs/screenshots/supervision.jpg)

ما قرره التطبيق ومن قرره. الأصفار هنا تعني أن لا شيء رُوجع بعد، لا أن العدادات معطلة.

### السجل

![السجل: سجل القرارات، فارغ قبل أول قرار](docs/screenshots/audit.jpg)

سطر لكل قرار، الأحدث أولًا. تأكيد مطابقة أو رفضها يكتب أول سطر.

### صحة الذكاء الاصطناعي

![صحة الذكاء الاصطناعي: لا نموذج مضبوط، وآخر قراءة نجحت](docs/screenshots/ai-health.jpg)

هل تُقرأ المنشورات وهل النموذج هو من يقرأها. «No model configured» هي الإجابة الصادقة على جهاز بلا `AI_BASE_URL`: الرسائل تصل وتُخزَّن، ولا شيء جديد يُقرأ.

شاشتان مستبعدتان لأنهما لا تعملان على هذه الشجرة: **AI Parsing** و **Debug recordings** ما زالتا تناديان المحرك القديم على `localhost:8082` بدلًا من `/api`، فكلتاهما تبقى على مؤشر تحميل. لم أضعهما هنا بدلًا من عرضهما كأنهما تعملان.

---

## 🏗️ البنية

```mermaid
flowchart TB
    subgraph Groups["مجموعات واتساب"]
        MSG["صيادلة وموزعون<br/>ينشرون عروضًا وطلبات"]
    end

    subgraph Gateway["whatsclaw، خدمة منفصلة"]
        SESSION["جلسة الصيدلية المرتبطة"]
    end

    subgraph App["فارما بروكر"]
        direction TB
        WH["POST /webhooks/whatsclaw<br/>توقيع HMAC، تخزين، رد 202"]
        API["/api، محمي بكوكي الجلسة<br/>messages • offers • requests • matches"]
        WORKER["queue:work<br/>يقرأ المنشورات ويجلب الوسائط"]
        SWEEP["webhooks:sweep<br/>كل دقيقة"]
    end

    MODEL["نموذج متوافق مع OpenAI"]
    DB[("PostgreSQL في الكونتينر<br/>SQLite على جهاز التطوير")]
    FILES[("storage/app/media")]
    UI["واجهة React، frontend/"]

    MSG --> SESSION
    SESSION -->|تسليم موقّع| WH
    WH --> DB
    SWEEP --> DB
    WORKER --> DB
    WORKER --> MODEL
    WORKER --> FILES
    API --> DB
    API --> FILES
    API -->|إرسال رد| SESSION
    UI -->|/api على نفس الأصل| API
```

| الجزء | اللغة | ما يفعله |
| --- | --- | --- |
| `server/` | Rust، Laravel for Rust 0.4 | الجلسة، واجهة JSON، صندوق الـ webhooks، وظائف الطابور، عميل النموذج، الترحيلات |
| `frontend/` | TypeScript، React 19 | الشاشات: TanStack Router و Query، الجداول، النماذج، Tailwind 4 |
| `frontend/contract/` | TypeScript، zod | التعريف الوحيد لكل مسار وشكل تناديه الواجهة |
| whatsclaw | خارج هذا المستودع | بوابة واتساب: جلسة مرتبطة لكل صيدلية، تسليمات موقعة داخلة، وإرسال خارج |
| PostgreSQL 17 | في الكونتينر | ما يُنشر |
| SQLite | على جهاز التطوير | ما تستخدمه الاختبارات والحاسوب المحمول، يختاره نص الاتصال |
| النموذج | متوافق مع OpenAI | يقرأ المنشور إلى عرض أو طلب، ويختار أي المنشورات تتزاوج |

المتصفح لا يكلم whatsclaw أبدًا. الوسائط تصل عبر `/media/messages/{id}` من بايتات يملكها هذا التطبيق، ومفتاح الجلسة يبقى على السيرفر.

---

## 📨 رحلة الرسالة الواحدة

```mermaid
sequenceDiagram
    autonumber
    participant W as whatsclaw
    participant H as /webhooks/whatsclaw
    participant I as webhook_inbox
    participant Q as queue:work
    participant M as النموذج
    participant D as قاعدة البيانات

    W->>H: تسليم موقّع
    H->>H: التحقق من HMAC
    alt التوقيع ناقص أو خاطئ
        H--xW: 401، لا شيء يُخزَّن
    else التوقيع صحيح
        H->>I: إدخال delivery_id (فهرس فريد)
        Note over I: إعادة نفس التسليم<br/>تُجاب بـ duplicate ولا تكتب شيئًا
        H-->>W: 202، الصف مُثبَّت قبل الرد
        H->>Q: حجز الصف، والعمل خارج مسار الطلب
        Q->>D: المشارك، المحادثة، الرسالة
        Q->>M: اقرأ المنشور
        M-->>Q: النوع، الاسم، التركيز
        Q->>D: message_reading
        alt قُرئ المنشور
            Q->>D: عرض أو طلب
        else فشلت القراءة
            Q->>D: القراءة بخطئها، والمنشور يبقى غير مقروء
        end
        Q->>D: تعليم التسليم كمنتهٍ
    end
```

ثلاث تفاصيل في هذا الرسم تستحق جملة لكل واحدة، لأن كل واحدة منها عطل حدث فعلًا:

- **الصف يُثبَّت قبل إرسال 202.** «مخزَّن» يجب أن تعني «مُثبَّت»، وإلا كان الرد وعدًا لا تستطيع العملية الوفاء به.
- **العمل يبدأ بعد الرد.** whatsclaw يوزع رسالة واحدة على عدة نقاط، ورد بطيء من هذه النقطة يعطل كل نقطة أخرى على الجلسة. القراءة البطيئة تؤخر رسالة بدلًا من أن تضيعها.
- **معرّف التسليم هو مانع التكرار.** ثابت عبر المحاولات وإعادات نفس التسليم، والفهرس الفريد يحوّل المحاولة الثانية إلى «مكرر» بدلًا من منشور ثانٍ.

---

## ⚖️ المطابقة

```mermaid
flowchart LR
    subgraph In["منشورات مفتوحة"]
        O["عرض"]
        R["طلبات"]
    end
    C["قائمة المرشحين<br/>لا شيء يُصفّى بالاسم أولًا"]
    M["النموذج يختار الأزواج<br/>ويقول لماذا بكلماته"]
    P[("matches<br/>pending")]
    H{"شخص يقرر"}
    OK["مؤكد"]
    NO["مرفوض"]
    A[("audit_events<br/>من قرر، ومتى")]

    O --> C
    R --> C
    C --> M
    M --> P
    P --> H
    H -->|تأكيد| OK
    H -->|رفض| NO
    OK --> A
    NO --> A
```

Rust يجلب المنشورات المفتوحة ويخزن الإجابة؛ وهو لا يقرر. لا شيء يُصفّى بالاسم أولًا، لأن شخصين يكتبان دواءً واحدًا بطريقتين هو بالضبط الزوج الذي لا يجوز أن يضيع. كل اقتراح يحمل سبب النموذج، فيقرأ المراجع لماذا ينتمي منشوران لبعضهما قبل أن يوافق.

المطابقة تنتقل من `pending` إلى `confirmed` أو `rejected` مرة واحدة، على يد شخص. القرار والملاحظة وأي سعر متفق عليه تُكتب على الصف، وحدث في السجل يسجل من اتخذه.

---

## 🛡️ ماذا يحدث حين يفشل شيء

```mermaid
stateDiagram-v2
    [*] --> stored: تسليم موقّع ومُثبَّت
    stored --> processing: عامل يحجزه
    processing --> processed: العمل انتهى
    processing --> stored: فشل، والمحاولات أقل من 3
    processing --> failed: فشل 3 مرات
    processing --> stored: انتهت مهلة الحجز فأعاده المسح
    processed --> [*]
    failed --> [*]: شخص يقرأ الخطأ
```

| الحاجز | ما يحمي منه |
| --- | --- |
| HMAC على الـ webhook | أي شيء على الشبكة ينشر رسالة داخل بيانات الصيدلية |
| `delivery_id` فريد | محاولة ثانية، أو إعادة، أو عاملان يأخذان نفس التسليم |
| حجز بمهلة 120 ثانية | عملية تموت في منتصف التسليم وتترك الصف محجوزًا للأبد |
| `webhooks:sweep` كل دقيقة | صفوف مات عاملها، تُعاد دون أن يلاحظ أحد |
| ثلاث محاولات ثم `failed` | منشور واحد غير مقروء يستهلك يوم المسح كله |
| `schema:check` | قاعدة بيانات مبنية من شجرة غير الشجرة التي أمامها الثنائي |

`schema:check` هو الأسهل في تجاهله والأغلى في نسيانه. `build.rs` يحسب بصمة أسماء وبايتات كل ملف ترحيل ويزرعها في الثنائي، وأول تشغيل يسجل تلك البصمة، وكل تشغيل بعده يقارن. عدم التطابق يخرج بشيفرة غير صفرية ويقول: أنشئ قاعدة البيانات من جديد. الترحيلات تُعدَّل في مكانها ما دام المشروع تحت التطوير، فقاعدة بيانات دائمة موجودة أصلًا كانت ستبقي المخطط القديم وتعلن النجاح.

---

## 🚀 تشغيله

### على جهاز تطوير، SQLite وعمليتان

تحتاج Rust 1.99+ و Node 22+، ونموذجًا إذا أردت أن تُقرأ المنشورات.

```sh
# السيرفر
cd server
cp .env.example .env          # APP_KEY لازم 32 بايت، وDATABASE_URL يختار المحرك
cargo run -- migrate
cargo run -- db:seed demo     # 5 عروض و6 طلبات و11 رسالة، للنظر في التطبيق
PHARMA_USER_PASSWORD='…' cargo run -- user:create --name "صيدلي" --email "you@example.test"
cargo run -- serve --host 127.0.0.1 --port 8000
```

```sh
# الواجهة
cd frontend
(cd contract && npm ci)       # اعتماديات عقد oRPC
npm ci
npm run dev                   # http://localhost:3000، ويمرر /api و /login و /logout إلى :8000
```

`npm run build` ينتج الواجهة في `frontend/dist`، و `vite preview` يقدمها بنفس الممررات الثلاثة، وهكذا التُقطت صور الشاشات أعلاه.

طابور التطوير هو `QUEUE_CONNECTION=database`، فالقراءات تنتظر عاملًا:

```sh
cd server && cargo run -- queue:work
```

بدونه يقبل التطبيق كل تسليم ويخزنه ولا يقرأ منه شيئًا، وكل الشاشات تبدو سليمة. الـ compose في الكونتينرات يجعل هذا الخطأ مستحيلًا لأنه يشغّل العامل كخدمة مستقلة.

### في الكونتينرات

```mermaid
flowchart TB
    BROWSER["المتصفح"] -->|"127.0.0.1:8090"| WEB
    subgraph Host["الجهاز"]
        direction TB
        WEB["web، nginx<br/>المنفذ المنشور الوحيد"]
        S["server<br/>pharma-broker serve"]
        WK["worker<br/>pharma-broker queue:work"]
        MIG["migrate، مرة واحدة<br/>migrate ثم schema:check"]
        P[("postgres:17<br/>وحدة pgdata")]
        MODEL["Docker Model Runner<br/>/engines/v1"]
    end
    WEB -->|"/api, /login, /media"| S
    MIG --> P
    S --> P
    WK --> P
    S --> MODEL
    WK --> MODEL
```

الملف هو `docker-compose.rewrite.yaml`: `postgres`، ثم `migrate` مرة واحدة، ثم `server` و `worker` من نفس الصورة، ثم `web` كـ nginx والمنفذ المنشور الوحيد، على loopback (`127.0.0.1:8090`). اسمه `.rewrite` ما دام `docker-compose.yaml` الخاص بالشجرة الأصلية في المستودع.

```sh
POSTGRES_PASSWORD='…' docker compose -f docker-compose.rewrite.yaml up -d --build
```

النموذج من Docker Model Runner على الجهاز: الـ compose يزرع عنوانه في `AI_BASE_URL` واسمه في `AI_MODEL`، ويضبط `--reasoning-budget 0`. المسار `/engines/v1` وليس `/v1`؛ المسار الخطأ يبدو تمامًا كنموذج متوقف. الكونتينرات تصل إلى الجهاز عبر `host.docker.internal`.

إذا كان whatsclaw في كونتينر على نفس الجهاز، لا توسّع المنفذ إلى `0.0.0.0`. إما أن تضعه على شبكة هذا المشروع وتنادي `http://web/webhooks/whatsclaw`، أو تنشر على بوابة الجسر (`172.17.0.1:8090`). في `AGENTS.md` الطريقتان وما يفتحه كل منهما.

---

## ⚙️ التكوين

السيرفر يقرأ بيئته؛ لا سرّ في الشجرة.

| المتغير | الافتراضي | ما يفعله |
| --- | --- | --- |
| `APP_KEY` | لا شيء، مطلوب | 32 بايت؛ `cargo run -- key:generate` يكتب واحدًا |
| `APP_URL` | `http://localhost:8000` | العنوان الذي يراه التطبيق، وهو ما يحدد علم `Secure` على الكوكي |
| `DATABASE_URL` | `postgres://…` | `sqlite:///path?mode=rwc` يختار SQLite؛ النص يختار المحرك |
| `SESSION_DRIVER` | `database` | الجلسات في قاعدة البيانات |
| `QUEUE_CONNECTION` | `database` | القراءات وجلب الوسائط ينتظران `queue:work` |
| `WHATSCLAW_BASE_URL` | لا شيء، مطلوب | البوابة، مثل `http://127.0.0.1:3000` |
| `WHATSCLAW_SESSION_KEY` | لا شيء، مطلوب | مفتاح الجلسة. على السيرفر فقط؛ المتصفح لا يراه |
| `WHATSCLAW_WEBHOOK_SECRET` | لا شيء، مطلوب | السر الذي تُوقَّع به التسليمات إلى هذه النقطة. سرنا وحده |
| `WHATSCLAW_OPERATOR_JID` | فارغ | الصيدلي الذي تصله إشعارات المطابقات |
| `WHATSCLAW_MEDIA_MAX_BYTES` | `8388608` | الوسائط الأكبر تُرفض وتُسجَّل، ولا تُقتطع |
| `WHATSCLAW_MEDIA_DIR` | `storage/app/media` | مكان كتابة الوسائط المجلوبة |
| `AI_BASE_URL` | غير مضبوط | نقطة متوافقة مع OpenAI. غير مضبوطة تعني أن لا شيء يُقرأ |
| `AI_MODEL` | `qwen` | اسم النموذج المرسل مع كل نداء |
| `AI_API_KEY` | فارغ | يُرسل كرمز bearer عند ضبطه |
| `AI_PROMPT_VERSION` | `3` | يتغير عند تغير الأمر، فلا تختلط قراءتان |

بلا `AI_BASE_URL` يعمل التطبيق: الرسائل تصل وتُخزَّن وتُعرض، وشاشة صحة الذكاء الاصطناعي تقول إنه لا نموذج مضبوط. هذا هي الحالة التي التُقطت فيها صورة الشاشة أعلاه.

---

## 🔌 واجهة HTTP

كل مسار تحت `/api` خلف كوكي الجلسة. العقد في `frontend/contract/src/contract.ts` هو نفس القائمة كمخططات zod، و `contract/src/check-against-server.ts` يثبت أن سيرفرًا يعمل ما زال مطابقًا لها.

| الطريقة | المسار | ما يفعله |
| --- | --- | --- |
| `GET` | `/api/session` | من المسجل دخوله |
| `GET` | `/api/stats` | أرقام لوحة المتابعة |
| `GET` | `/api/messages` | المنشورات المخزنة، بترشيح وتصفح |
| `GET` | `/api/messages/{message}` | منشور واحد بقراءته وعناصره |
| `POST` | `/api/messages/text` | إرسال رسالة عبر الجلسة المرتبطة |
| `POST` | `/api/messages/{message}/reparse` | إعادة قراءة منشور |
| `GET` | `/api/messages/failed` | منشورات فشلت قراءتها |
| `POST` | `/api/messages/bulk/reparse`، `/bulk/delete` | الشيء نفسه لمجموعة مختارة |
| `GET` | `/api/offers`، `/api/requests` | طرفا السوق |
| `POST` | `/api/offers/{offer}/reclassify` | نقل منشور إلى الطرف الآخر |
| `POST` | `/api/requests/{request}/reclassify` | الاتجاه الآخر |
| `GET` | `/api/matches` | الأزواج المقترحة، بترشيح بالحالة |
| `POST` | `/api/matches/run` | سؤال النموذج عن أزواج بين المنشورات المفتوحة |
| `PATCH` | `/api/matches/{match}` | تأكيد أو رفض واحدة، بملاحظة وسعر متفق عليه |
| `GET` | `/api/medications`، `/{id}/aliases` | الأدوية والإملاءات التي تأتي بها |
| `POST` | `/api/medications`، `/api/medications/aliases` | إضافة دواء أو إملاء |
| `PATCH` | `/api/medications/{id}` | إعادة تسمية دواء |
| `GET`/`POST`/`DELETE` | `/api/priority-medications` | الأدوية التي تتابعها الصيدلية أولًا |
| `GET` | `/api/participants`، `/api/groups` | من ينشر، وأين |
| `GET` | `/api/audit-events` | كل قرار، مع من اتخذه |
| `GET` | `/api/ai/health` | هل تُقرأ المنشورات، وبواسطة ماذا |
| `POST` | `/webhooks/whatsclaw` | تسليمات موقعة من البوابة. ليست خلف الجلسة، بل HMAC |
| `GET` | `/media/messages/{message}` | وسائط منشور، من بايتات يملكها التطبيق |
| `GET` | `/up` | فحص الصحة |

---

## 🧪 الاختبارات

```sh
cd server && cargo test        # 72 اختبارًا، خضراء على هذه الشجرة
cd frontend && npm test        # 75 اختبارًا في 14 ملفًا، خضراء على هذه الشجرة
cd frontend && npm run build   # vite build ثم tsc على الواجهة
```

الاختبارات تعمل على SQLite، ولهذا توجد جولة Postgres في `AGENTS.md`: عطل واحد اختبأ خلف هذا الاختلاف (فحص تكرار كان يصح فقط حيث تُسنَد المعرّفات عند التثبيت بكاتب واحد)، و«يصح على الاثنين» اعتقاد حتى يُجرَّب على المحرك الثاني.

---

## 📁 هيكل المشروع

```
pharma-broker/
├── server/                       # تطبيق Rust
│   ├── src/
│   │   ├── app.rs                # إعداد التطبيق: الترحيلات، المصادقة، المسارات، الوسائط
│   │   ├── routes/               # web و api و webhooks
│   │   ├── http/handlers/        # وحدة لكل مورد
│   │   ├── http/middleware/      # فحص HMAC، وInertia
│   │   ├── jobs/                 # ParseMessage و FetchMedia
│   │   ├── services/             # قارئات النموذج، إرسال وجلب whatsclaw، البصمات
│   │   ├── actions/              # قراءة منشور، أحداث الجلسة
│   │   ├── models/               # وحدة لكل جدول
│   │   └── console/              # الأوامر: migrate، db:seed، user:create، schema:check
│   ├── database/migrations/      # تُعدَّل في مكانها، ولا تُضاف إليها
│   ├── database/seeders/         # بيانات تجريبية للنظر في التطبيق
│   ├── tests/                    # اختبارات سلوكية
│   └── build.rs                  # يحسب بصمة الترحيلات داخل الثنائي
├── frontend/                     # واجهة React
│   ├── src/routes/               # ملف لكل شاشة
│   ├── src/components/           # أجزاء الشاشات
│   ├── contract/src/             # عقد oRPC ومخططات zod
│   └── docs/screenshots/         # صور هذا الملف
├── docs/rewrite/                 # كيف حلّت هذه الشجرة محل الأصلية
├── docker-compose.rewrite.yaml   # postgres، migrate، server، worker، web
└── AGENTS.md                     # القواعد التي كُتب بها هذا الكود
```

---

## 🗂️ الشجرة الأصلية

`bridge/` (Go، whatsmeow، عميل gRPC)، و `core/` (Rust، Axum، خادم gRPC، المطابق ذو الـ 24 وحدة)، و `proto/`، و `docker-compose.yaml`، و `Taskfile.yml` هي الشجرة التي حلّ هذا التطبيق محلها. ما زالت في المستودع، وليست ما يُشغَّل، وغير مصانة: whatsclaw حلّ محل الجسر، و `server/` حلّ محل المحرك. `docs/rewrite/` يسجل ما كان على الاستبدال الحفاظ عليه ولماذا. لا شيء في هذا الملف يصف تلك الشجرة بعد الآن.

---

## 📄 الرخصة

MIT. انظر [server/LICENSE.md](server/LICENSE.md).

## 🙏 شكر

- [Laravel for Rust](https://github.com/laravel-rust/laravel-rust) لإطار التطبيق
- [whatsmeow](https://github.com/tulir/whatsmeow) لبروتوكول واتساب، عبر whatsclaw
- [TanStack](https://tanstack.com) للراوتر وطبقة الاستعلام والجداول
- [shadcn/ui](https://ui.shadcn.com) و [Radix](https://www.radix-ui.com) للمكونات
- صيادلة الجيزة الذين أجابوا «المنشور ده يعني إيه»

</div>
