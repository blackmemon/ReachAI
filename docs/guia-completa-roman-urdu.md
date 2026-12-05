# ReachAI ki Mukammal Roman Urdu Guide

Yeh guide ReachAI ke mojooda source code aur screen app ko dekh kar likhi gayi hai. Is mein jo cheez abhi sirf namoona, khali screen, ya tayyar na hone wala hissa hai, usay wazeh taur par bataya gaya hai. Is liye kisi khali tab ko chalti hui service na samjhein.

Screen par button aur field ke naam English mein hain. Neeche un ka matlab aur istemaal asaan Roman Urdu mein samjhaya gaya hai.

## 1. ReachAI kya karta hai

ReachAI aik workspace hai jahan team:

- People aur Companies ke records rakhti hai.
- Records ko Lists mein jama karti hai.
- Adhoori maloomat wale records Enrichment mein dekhti hai.
- Emails, Sequences, Tasks, Calls, Conversations aur Meetings ka record rakhti hai.
- Contracts aur un ke Milestones track karti hai.
- Research, Campaigns, Schedule aur Reports ke records sambhalti hai.
- Users, roles, permissions, AI aur external integrations ka intizam karti hai.

Har company ka data alag tenant mein hota hai. Kisi user ko kaun sa page ya action milega, yeh us ke role aur permissions se tay hota hai.

## 2. Server chalana aur account mein dakhil hona

### Local server ke liye zaroori cheezen

Server ke liye Rust stable aur PostgreSQL 14 ya us se naya version chahiye. Database mein PostgreSQL ka `pg_trgm` extension bhi hona chahiye. Browser wali screen banane ke liye `wasm32-unknown-unknown` Rust target aur project ke `Cargo.lock` ke mutabiq `wasm-bindgen-cli` chahiye.

Windows PowerShell mein server ke environment variables set kar ke usi terminal se server chalaya jata hai. Neeche placeholders ko apni local values se badlein; master key ko kisi ke saath share na karein:

```powershell
$env:REACHAI_DATABASE_URL = "postgres://<user>:<password>@localhost/reachai"
$env:REACHAI_MASTER_KEY = "<64 hexadecimal characters>"
$env:REACHAI_BASE_URL = "http://127.0.0.1:8080"
$env:REACHAI_LISTEN = "127.0.0.1:8080"
$env:REACHAI_STATIC_DIR = "dist"
$env:REACHAI_SECURE_COOKIES = "false"
cargo run --release -p gateway
```

`REACHAI_MASTER_KEY` 32 random bytes ko hex mein likha hua 64-character key hota hai. Is mein sirf `0-9` aur `a-f` characters hon. Har restart par wohi key istemaal karein; yeh saved provider credentials ko encrypt karne ke kaam aati hai. `REACHAI_SECURE_COOKIES=false` sirf apne local, plain-HTTP istemaal ke liye hai. HTTPS wali live site par secure cookies band na karein.

Browser bundle banane ke liye repository ka `scripts/build_wasm.sh` istemaal hota hai. Windows par yeh Git Bash ya WSL mein chalaya ja sakta hai. Phir browser mein `http://127.0.0.1:8080/` kholen. Pehle public sign-in screen aati hai; sign-in ke baad `/app/` khulta hai. Server start hote waqt database migrations chalata hai. Migration permission ya version mismatch aaye to server ke error ko theek kiye baghair tables ko khud se delete ya badalna data ko nuqsan pohancha sakta hai.

### Sign-in screen

- **Sign in:** apna email aur password likh kar `Sign in` dabayen.
- **Create company:** pehli martaba workspace banane wala shakhs company ka naam, apna naam, email aur password deta hai. Yeh pehla account Owner hota hai.
- **Accept invite:** pehle se invite kiye gaye user ka email, invite code aur password le kar `Join` dabayen. Invite code Settings ke Users tab mein banaya jata hai.

Sign-in ke baad company ke records aur pages role-based permissions ke mutabiq dikhte hain. Agar koi page nazar na aaye to company Owner se role aur permissions check karwayen.

### Public home aur qanooni maloomat

Sign-in se pehle public home par account ke tabs aur footer links hote hain. Footer ke `Privacy Notice`, `Terms` aur `Cookie Notice` links par mutaliqa matn khulta hai. Cookie banner ka `OK` dabane se banner dekha hua browser mein yaad rakha jata hai; `Read the Cookie Notice` us notice par le jata hai. Privacy Notice account/business data, provider ko bheji jane wali maloomat, company ke andar data access, retention, user choices aur security samjhata hai. Terms mein outreach/opt-out ki zimmedari, providers ki alag sharaait aur service availability ka zikr hai. Cookie Notice session cookie, theme aur notice preference batata hai, aur tracking/advertising cookies na hone ka bayan deta hai. `Terms` ke andar ka matn khud kehta hai ke yeh ibtidai draft hai aur operator ko customers ke liye istemaal se pehle qanooni review karwana chahiye.

## 3. Screen ka naqsha aur navigation

### Baen taraf ka navigation

Sidebar mein pages in groups mein hain:

| Group | Pages |
|---|---|
| Overview | Dashboard, Tasks |
| Contacts | People, Companies, Lists, Enrichment |
| Outreach | Emails, Templates, Sequences, Domain Health, Calls |
| Sales | Conversations, Meetings, Contracts, Follow-ups |
| Research | Research |
| Campaigns | All Campaigns, Schedule |
| Administration | Reports, Settings, Help |

Sidebar ke group title se group ke pehle dikhaye gaye page par ja sakte hain. Har page link apne mutaliqa page ko kholta hai. Chhoti screen par `panel` icon sidebar ko kholta ya band karta hai. Sidebar ke neeche user ka naam aur role hota hai; `x` icon se sign out hota hai.

Alag **Contacts** naam ka page nahin hai: People aur Companies ke records Contacts group mein hain.

### Upar ki bar

- **ReachAI** ke saath wala search box `Search anything...` abhi sirf zahiri control hai; is par global search ka action laga hua nahin. Har table ka apna kaam karne wala search box hota hai.
- **Add ...** button sirf un pages par nazar aata hai jahan naya record banaya ja sakta ho aur aap ke paas create permission ho.
- **Suraj/chand** icon dark aur light theme badalta hai.
- **Bell** icon notification inbox nahin kholta; yeh Settings ke Notifications tab par le jata hai. Is par dikhne wala dot bhi notification list ka saboot nahin.
- **Avatar** aap ke Profile settings kholta hai.

### Aam table ka istemaal

Zyada tar modules mein aik jaisa data table hai:

1. **Search:** table ke search box mein lafz likhein; Enter se search chalayen. Har module ka search usi table ke records tak mehdood hai.
2. **Sort:** column heading par click se us column par sorting badalti hai.
3. **Filter:** `Filter` se side panel khulta hai. `Apply filters` chuni hui sharaait lagata hai; `Clear all` unhein hata deta hai. `Advanced condition` mein column, condition aur value de kar mazeed filter banaya ja sakta hai.
4. **Quick filters:** jahan status ya type ke chips hon, un par click se table us value tak mehdood hota hai.
5. **Record kholna:** pehle column mein record ke naam par click karein. Aksar record right-side drawer mein khulta hai. Kuch modules apna alag detail page dikhate hain.
6. **Create ya edit:** `Add ...` se naya record; khule record mein `Save` tabdeeliyan mehfooz karta hai. `Cancel` ya `x` se form band hota hai.
7. **Delete:** `Delete` ke baad tasdeeq ke liye `Yes, delete` dabana hota hai.
8. **Pages:** zyada records hon to `Previous` aur `Next` se aglay ya pichlay page par jayen. Neeche maujooda page aur selected records ka count aata hai.
9. **Horizontal/vertical scroll:** table ka pehla naam wala column aur desktop par aakhri Actions column apni jagah rehte hain. Darmiyani hissa dono taraf scroll hota hai.

### Dropdowns aur multi-select

ReachAI ke custom dropdown mein `Search options...` se options dhoonde ja sakte hain. Aik waqt mein chhay options tak dikhte hain; baqi options ke liye dropdown ke andar scroll karein. Search input dropdown ki available chaudai ka aadha hissa leta hai.

Har dropdown multi-select nahin hai. Filter row aur advanced filter panel ke kuch dropdown multi-select hain; aam record fields jaise Status, Type, ya Role aik waqt mein aik option leti hain. Kuch purane/native dropdowns custom searchable dropdown nahin hain. Is liye multi-select ko har dropdown ka feature na samjhein.

## 4. Dashboard

Dashboard mukhtasar kaam aur activity ka jaiza deta hai:

- KPI cards mein People, Emails, Conversations aur Contracts ki tadaad.
- **Tasks** card mein task, due date/owner aur status; `View all` se Tasks page.
- **Follow-ups** card mein contact aur agla action; `View all` se Follow-ups page.
- Agar list khali ho to `Nothing here yet.` dikhai deta hai.

Dashboard cards dekhne ke liye hain; naya task ya follow-up banane ke liye mutaliqa page kholen.

## 5. Tasks

Tasks page ko `Task manager` kaha jata hai. Upar ke chips:

- `Pending`: `Open` status wale tasks.
- `In Progress`: `In progress` status wale tasks.
- `Completed`: `Done` status wale tasks.
- `Overdue`: due date ke mutabiq purane tasks.

`New task` se form khulta hai. Fields:

- `Task` (zaroori), `Type`, `Contact`, `Assigned to`, `Priority`, `Due`, `Status`, `Company`, `Created by`.
- Priority: High, Medium, Low.
- Status: Open, In progress, Done.

`Save task` se naya task aur `Save` se purana task mehfooz hota hai. Task ki table ke naam par click kar ke detail/edit dialog khol sakte hain. Is page par aam record table ki tarah bulk selection nahin.

## 6. People

People mein har shakhs ka contact aur kaam se mutaliq data hota hai. `Add person` ya table ke add button se form kholen. Fields:

- `Name` (zaroori)
- `Company`, `Industry`, `Job Title`
- `Phone Number`, `Email`, `Links`, `Website`, `Location`
- `Status`: Active, Replied, Meeting booked, Not interested, Do not contact.

### Aik shakhs ke kai phone, email, link ya website

`Phone Number`, `Email`, `Links` aur `Website` ke neeche `Add another` dabayen, phir har value ko alag input mein likhein. Teesri, chauthi aur mazeed values ke liye bhi yahi karein. Doosri ya baad ki value ko us ke `x` icon se hata sakte hain. Database mein yeh values semicolon se alag rakhi jati hain; import mein semicolon, `|` ya line break se alag values parhi jati hain. Comma ko alag value ka separator na samjhein.

### People profile

Naam par click karne se profile panel khulta hai. `Overview` mein mukammal naam, company, industry, job title, phone numbers, email addresses, website, location, social/professional links aur status nazar aate hain. Khali fields `Not added` hoti hain; missing fields ki tadaad aur naam bhi dikhte hain. `Edit` se source record update karein. Company maujood ho to `Open company profile` Companies page kholta hai.

Profile ke tabs:

- `Emails`, `Calls`, `Conversations`, `Meetings`, `Follow-ups`, `Contracts`: is profile panel mein in records ka shakhs ke saath automatic link abhi tayyar nahin. `Open ...` mutaliqa page kholta hai; wahan search karke record dhoondein.
- `Activity`: is shakhs ki activity history abhi store nahin hoti.

`Edit` se profile ka edit drawer kholen; is drawer ke actions:

- `Start AI call`: connected AI calling provider, us ka assistant aur phone number darkar hain.
- `Mark as replied (stop follow-ups)`: is shakhs ke tamam active sequence follow-ups rokta hai. Yeh manual action hai; email reply khud-ba-khud detect karne ka inbox sync maujood nahin.

AI call action phone field se aik valid number leta hai. Agar Phone Number mein kai values hon to un ka semicolon wala majmua valid phone nahin hota; call shuru karne se pehle field mein sirf aik number rakhein.

## 7. Companies

Companies mein organization ka record hota hai. Fields:

- `Company` (zaroori), `Industry`, `Company Size`
- `Phone Number`, `Email`, `Website`, `Location`, `People`, `Status`
- Company Size: 1-10, 11-50, 51-200, 201-500, 501-1000, 1000+.
- Status: Active, Paused, Draft, Completed, Archived.

Company form mein `Phone Number`, `Email` aur `Website` ke liye `Add another` se aik se zyada values alag inputs mein rakhi ja sakti hain. Company resource mein `Links` field nahin hai. Company profile khol kar `Edit` se data badlein. People aur Companies tables mein columns ko Settings ke Data Grid tab se chhupaya, dikhaya aur reorder kiya ja sakta hai; pehla naam wala column hamesha dikhai deta hai.

## 8. Lists

Lists, People ya Companies ko group karne ke liye hain. Tabs `People lists` aur `Company lists` se qisam chunein; `New list` dabayen.

List fields:

- `List name` (zaroori), `Records`, `Campaign`, `Industry`, `Location`, `Market`
- `Your access`, `Shared`, `Updated`, `Description`, `Type`, `Status`
- `Type`: Contacts ya Companies.

### People/Companies ko List mein jama karna

1. People ya Companies table mein har matlooba row ka checkbox chunein; table header ka checkbox is page ki tamam rows select karta hai.
2. Neeche `Add to list` dabayen.
3. Aik ya zyada compatible Lists par checkbox lagayen.
4. `Add to lists` dabayen. People sirf Contacts type List mein aur Companies sirf Companies type List mein ja sakti hain.

Yeh operation List ki member table mein link banata hai aur List ka `Records` count update karta hai; source Person ya Company record ko badalta nahin. List detail page par Members ka hissa abhi placeholder hai. List ke `Edit details` drawer mein members ke naam dekhe ja sakte hain.

## 9. Enrichment

Enrichment alag se banaye gaye record nahin; yeh People aur Companies se nikali hui list hai. Agar source record ke kisi bhi registered field ki value khali ho to woh yahan aata hai. Tamam fields bharne par woh list se nikal jata hai. `People` aur `Companies` tabs se qisam chunein.

Table mein record ka naam, kuch maujooda fields, `Missing field` aur `Fields found` dikhte hain. Row ka `Edit` action asal Person ya Company record kholta hai; `Edit` kar ke missing values source record mein bharna hota hai. Enrichment khud internet se data nahin dhoondta aur na hi data ko apne aap bhar deta hai.

## 10. Emails

Emails page mein upar search box naam, email, subject aur message ke alfaaz mein dhoondta hai. `Export` email records export karta hai, agar aap ke role ko export permission ho. `Email setup` Settings kholta hai; wahan Integrations mein provider connect/configure karein. `Compose` se email record banaya ja sakta hai. Fields:

- `To` (zaroori), `Subject` (zaroori), `Message`, `Campaign`, `Date`, `Status`.
- Status: Draft, Scheduled, Sent, Replied, Failed.

Side folders/chips status filter hain:

- `Sent` mein Sent aur Replied.
- `Scheduled`, `Drafts`, `Bounced` (Failed) mutaliqa status dikhate hain.
- `Inbox`, `Starred / Flagged`, `Archive`, `Spam / Junk`, `Trash / Bin` ke liye is version mein mailbox se aane wala data nahin; yeh folders khali reh sakte hain.

Record kholne par To, subject, message, date, campaign aur status dikhte hain. `Edit` se badlein. `Send this email` tabhi kaam karta hai jab Settings > Integrations mein email provider connected ho aur `From` email Configure mein set ho. Provider se bhejne par status Sent aur date save hoti hai; nakaami par record Failed hota hai. Incoming inbox/reply sync is screen mein abhi nahin.

## 11. Templates

`Custom templates` table mein `New template` ya kisi template ke naam par click karein. Abhi sirf yeh values save hoti hain:

- `Template name` (zaroori), `Category`, `Status`, `Subject`.
- Category: Intro, Follow-up, Meeting, Reply, Other.
- `Used in sequences` aur `Updated` table mein dikhte hain.

Editor mein `Save template` aur maujooda template ke liye `Delete` hain. `Preview` tab category aur subject dikhata hai. `HTML`, `Plain text` aur message body preview tayyar nahin, kyun ke template ka message body abhi store nahin hota. Templates page ka matn kehta hai ke sequences inhi templates ko use karti hain, lekin sequence step ka apna subject aur message hota hai; body wala template workflow abhi mukammal nahin.

## 12. Sequences

Sequence email steps ki tartib hai. `New sequence` se record banayen. Sequence record mein `Sequence`, `Steps`, `Enrolled`, `Active`, `Replied`, `Status`, `Reply rate` aur `Note` fields hain.

`Create a sequence with AI` ka card filhal jaankari deta hai; is par prompt ya AI sequence banane ka button nahin.

Sequence kholne par tabs milte hain:

- `Builder`: `Add a step` se step jorein. Har step mein `Step name`, wait ki tadaad, `hours`/`days`/`weeks`, `Subject` aur `Message` set karein. Message mein `{{first_name}}` aur `{{company}}` istemaal ho sakte hain. Follow-up ka subject khali chhorne se pehle email ki thread ka subject rehta hai. `Count business days only` weekend chhor deta hai; `Reply in the same thread` pehle email ke thread mein bhejne ka flag hai.
- Har step ke `Edit`, `Duplicate`, upar/neeche move aur delete controls hain. Tabdeeliyan `Save steps` se server par save hoti hain.
- `Enrollment`: email addresses comma se alag likh kar `Enroll` dabayen; eligible People enroll hote hain. Is view mein enrollment state, agla step, agla waqt ya error dikhte hain.
- `Activity`: activity log abhi store nahin hota.
- `Analytics`: Enrolled, Active, Replied aur Reply rate fields.
- `A/B tests`: abhi data aur feature maujood nahin.
- `Rules and schedule`: person ko `Mark as replied` karna us ke follow-ups rokta hai. Step ka wait time aur business-days setting bhejne ka waqt tay karti hai.

`Follow-ups` page ka `Add contacts` dialog aik ya zyada People chunn kar aik sequence mein enroll karta hai. Dialog mein naam, company ya email se contacts dhoondhein. Enrollment aik valid email address chahta hai; agar Person ke Email field mein semicolon se juri kai addresses hon to woh aik valid address nahin samjhe jate aur record skip ho sakta hai. Pehle se enrolled, ya `Do not contact`/`Not interested` status wale records bhi skip ho sakte hain. Dialog unsubscribed contacts ka bhi zikr karta hai, lekin backend ka maujooda check in statuses aur valid email par hota hai. Server due steps ko taqreeban har minute check karta hai. Email provider na ho ya send nakaam ho to sequence reason ke saath failed/stopped hota hai; woh andha-dhund retry nahin karta.

## 13. Domain Health

Is page ke tabs `Checker`, `History`, `Domains` hain:

- `Checker`: domain naam likh kar `Check Domain Health` dabayen. Server SPF, aam DKIM selectors aur DMARC ke asal DNS TXT records dekhta hai. Result Domains tab mein save hota hai.
- `Domains`: saved domain record aur SPF, DKIM, Reputation, Status fields.
- Kisi Domain record mein `Check SPF, DKIM and DMARC now` se dobara check karein.
- `History`: scan-history ka layout hai, magar scan history abhi store nahin hoti.

SMTP tests, blacklist lookup, nameserver/mail-server checks aur live scan log is waqt nahin.

## 14. Calls

Calls page ke tabs:

- `Calls list`: `Log call` se manual call record banayen. Fields: Contact (zaroori), Direction (Outbound/Inbound), Duration, Date, Outcome. Outcome: Interested, Not Interested, No Answer, Busy, Wrong Number, Voicemail, Meeting Booked, Follow-up Required.
- `AI agents`: abhi agent records ya `New agent` workflow nahin.
- `AI campaigns`: abhi campaign records nahin.
- `Call log`: logged calls ki Contact, When, Direction, Duration aur Outcome list; `Open` se record khulta hai.

Person profile ka `Start AI call` Vapi ya Retell integration aur us mein configure kiya hua assistant/phone number mangta hai. Browser/phone par aam call karne ke liye Twilio ya Telnyx jaisa Phone calling provider alag integration hai. Provider ke baghair manual call logging hi istemaal karein.

## 15. Conversations

Conversations mein record ke Contact, Company, Channel (Email, Phone, Text, Chat) aur Status fields hote hain. `Chat view` aur `Table view` se layout badlein. Chat view mein search aur channel chips se conversation chunein; `Edit` se record badlein. Detail panel channel, company aur status dikhata hai.

Is version mein conversation messages/transcript history store nahin hoti. Is liye yeh messaging inbox nahin hai.

## 16. Meetings

Meetings page ke tabs:

- `Calendar`: mahina pichhe/aage karne ke arrows, `Today`, aur din par click karke us din ki meetings. Saath mein `Upcoming Meetings` ki chhoti list hoti hai. Meeting record kholne ke liye us par click karein. Connected external calendar ke baghair sirf ReachAI mein manually save hui meetings dikhengi.
- `Meetings`: `Add Meeting` se record banayen. Fields: Meeting (zaroori), With (zaroori), Date, Time, Length, Status (Scheduled/Held/Cancelled/No-show), Host, Calendar.
- Khule meeting record mein `Create video meeting with the connected provider` Zoom ya Google Meet se link banata hai; provider na ho to action nahin chalega.
- `Booking links`: booking links abhi database mein save nahin hote. Public booking page bhi set up nahin.
- `Inbound routing`: website form endpoint aur routing rules abhi connected/stored nahin; real inbound requests nahin aate.
- `Analytics`: dikhaye gaye totals current loaded meetings par mabni hain; code is tab mein aik waqt mein zyada se zyada 25 loaded rows gin sakta hai. Rescheduled count, date presets aur weekly trend store nahin.
- `Integrations`: Calendar, Video, recording/transcript, AI prep/summary/follow-up, CRM sync aur website form routing ki connection requirements dikhata hai. Yeh alag se integrations connect nahin karta; Settings > Integrations istemaal karein.

## 17. Follow-ups

Follow-ups ke KPI aur tabs:

- `All Follow-ups`: follow-up sequence mein enrolled contacts.
- `Sequences`: sequence records aur un ke steps.
- `Tasks`: Tasks records.
- `Automation Rules`: triggers, conditions aur actions ka khali layout; rules abhi save/run nahin hote.
- `Analytics`: step-wise reached, sent, delivery, open, click, reply, bounce aur meeting jaise columns ka layout; per-step natayij abhi store nahin.

Kuch KPI values, masalan Follow-up emails sent, Overdue tasks aur Meetings from follow-ups, filhal code mein `0` ke taur par dikhte hain; inhein mukammal tracking report na samjhein. `Add contacts` ka istemaal Sequences ke Enrollment workflow ke mutabiq hota hai.

## 18. Contracts

Contracts table mein `New contract` dabayen. Fields:

- `Contract` (zaroori), `Client`, `Person`
- `Type`: Fixed price ya Hourly.
- `Status`: Proposal, Offer sent, Offer review, Accepted, Rejected, Active, Completed, Closed.
- `Value`, `Start`, `End`.

Client Company aur associated Person links se mutaliqa module khulta hai. Detail page mein status ke mutabiq 8 marahil ka timeline hai. `Active` contract par `Complete contract` status ko Completed karta hai. `Edit` se details badlein.

Tabs:

- `Overview`: client, person, type, total amount aur start/end dates.
- `Milestones`: title, amount, due date ke saath milestone jorein; paid/not-paid totals dekhein. `Payment page` Stripe se payment link maangta hai; `Check payment` Stripe se status poochta hai. Milestone delete bhi kiya ja sakta hai. Payment provider na ho to status manually track hota hai, confirmed payment nahin.
- `Payments`: milestone totals aur pending/paid amounts. Withdrawals, fees aur earnings ka record abhi nahin.
- `Work diary`, `Feedback`, `Activity`: in contract histories ka data abhi store nahin hota.

## 19. Research

Research ke teen upar wale tabs `ReachAI`, `Competitors` aur `Data Collections` hain. Research assistant cards is waqt manually records jama karne ki hidayat dete hain; web par nayi companies ya competitors khud search karne ka feature maujood nahin.

### ReachAI

Is tab ke andar `Companies`, `Contacts`, `Lists` segments hain. Manually `Add company`, `Add contact` ya `Add list` karein. Company/contact search, industry, location, size, status jaise filters record table ko chhantte hain.

- Research company fields: Company (zaroori), Industry, Size, Location, Website, Email, Phone, Contacts, Progress, Status, Keywords.
- Research contact fields: Name (zaroori), Job Title, Company, Email, Phone Number, Location, Status.
- Research list fields: List (zaroori), Type (Companies/Contacts), Status.

KPI cards companies, contacts, qualified records aur average progress dikhate hain; yeh manually saved research records par mabni hain, automatic web search ka saboot nahin.

### Competitors

`Competitors` aur `Lists` segments hain. `Add competitor` se yeh fields rakhein:

- Competitor (zaroori), Industry, Website, Location, Size, Target Market, Threat Level, Status.
- Mazeed detail fields: Products and services, Positioning, Strengths, Weaknesses, Opportunities, Pricing.
- Threat Level: Low, Medium, High.

Competitor search ya analysis AI se automatic nahin hoti; records manually add hote hain. `Add list` se competitor list record ban sakta hai; isay People/Companies ki operational Lists se alag research resource samjhein.

### Data Collections

`Add collection` se Collection (zaroori), Source (zaroori), Records, Created, Complete aur Status fields wala record banayen. `Running`, `Completed` aur `Records collected` KPIs saved collection records se bante hain. Data source scrape/run karne wala collector workflow abhi nahin.

## 20. All Campaigns, Schedule aur Reports

Yeh teen pages generic record tables hain; yahan manual records banaye, edit aur delete kiye ja sakte hain. Yeh apne aap campaign send, calendar scheduling ya report calculation nahin karte.

- **All Campaigns:** Campaign (zaroori), Audience, Sent, Replies, Status, Note.
- **Schedule:** Campaign (zaroori), Start date, Time, Time zone, Status, Note. Table mein date/time display hota hai.
- **Reports:** Report (zaroori), Type, Period, Created, Status, Note.

In tables mein search, sort, filter, pagination, record actions aur export aam table ke usool ke mutabiq hain. Report ko create karna apne aap analytics calculate nahin karta.

## 21. Settings

Settings ke tabs role ke mutabiq nazar aate hain. Profile, Notifications aur Data Grid har signed-in user ke liye hain; company, users, roles aur integrations manage karne ke liye munasib permission chahiye.

### Company Details

Company name, Website, Industry, Country, Time zone, Address ke saath description, Products and services, Target audience, Target industries, Company size, Business model, Main markets, Company location, Unique selling points aur Competitive advantages save kiye ja sakte hain. Company size ke options: Not set, 1-10, 11-50, 51-200, 201-500, 501-1000, 1000+. Business model: Not set, B2B, B2C, B2B2C, Marketplace, SaaS subscription, Services or agency, Other. Baqi detail fields text hain. Yeh maloomat AI Assistant aur competitor research ke liye company context hai.

### Users

User list mein naam, email, role, active status aur invitation status dikhte hain. Manage permission wale user:

1. `Add user` form mein naam aur email likhein.
2. Role chunein aur `Add user` dabayen.
3. Screen par dikhaya gaya invite code naye user ko dein. Code sirf aik martaba dikhaya jata hai aur 7 din ke andar Accept invite par istemaal hota hai.
4. Har user ke `Actions` dropdown mein pending invitation ke liye `Resend invite`, role tabdeel karne ke liye `Make [role]`, aur account ko band/dobara active karne ke liye `Switch off`/`Switch on` chun sakte hain. Accepted invitation ke samne `Accepted`, warna invitation status dikhata hai.

System aakhri active Owner ko band ya Owner role se tabdeel nahin karne deta. Apna account khud band nahin kar sakte.

### Roles aur Permissions

- `Roles` mein `New role name` bhar kar `Create role` dabayen. Custom role `Delete` se mitaya ja sakta hai; built-in role remove nahin hota.
- `Permissions` mein Role dropdown se role chunein. People, Companies, Emails, Calls, Conversations, Meetings, Follow-ups, Sequences, Templates, Lists, Research, Competitors, Contracts, AI Assistant aur Settings ke liye `View`, `Create`, `Edit`, `Delete`, `Export`, `Manage` actions ki checkbox matrix hai. Custom role ki checkboxes tabdeel kar ke `Save permissions` dabayen; yahin se custom role `Delete role` bhi kiya ja sakta hai.
- Built-in roles edit/delete nahin kiye ja sakte. Default role behavior mein Owner/Admin ko tamam kaam, Member ko aam view/create/edit/export aur Viewer ko sirf view milta hai; custom permissions isay badal sakti hain.

### AI Assistant aur AI Usage

- **AI Assistant:** chat box mein sawal ya drafting ki darkhwast likhein. Assistant ko kaam karne ke liye connected Anthropic ya OpenAI provider chahiye. Yeh draft/suggestion deta hai; isay khud-ba-khud email bhejne ya external action lene wala na samjhein.
- System prompt dekhne/edit karne ke liye `View Prompt`/`Edit prompt` kholen. `Save prompt` custom prompt save karta hai; `Reset to default` built-in prompt wapas rakhta hai. Prompt manage karne ki permission darkar hai.
- Chat mein `Send` sawal bhejta hai aur jawab history mein dikhata hai; `Clear` chat history saaf karta hai.
- `AI provider` card ka `Connect`/`Configure` Integrations tab kholta hai. `AI response settings` mein `Default AI model` khaali chhorne se provider ka default model istemaal hota hai; `Tone` Professional, Friendly, Direct ya Formal hota hai; `Response length` Short, Medium ya Detailed hoti hai. `Monthly token limit (optional)` set kar sakte hain. Checkbox se saved Company Details ko company-related research ke context ke taur par on/off karein. Company details save na hon to `Open Company Details` wahan le jata hai. `Save` tabdeeliyan mehfooz karta hai.
- `Available AI capabilities` mein sequence follow-up email drafts aur meeting tayyari/summaries/follow-up ke liye provider darkar hota hai; research assistant filhal sample results dikhata hai; company-aware competitor research ke liye Company Details chahiye. Yeh status labels hain, har feature ki automatic ya live completion ki guarantee nahin.
- **AI Usage:** pichhle 30 din ke input/output token totals aur recent requests ka waqt, model aur token count dikhata hai. Usage limit provider connected ho to app se bheji jane wali requests par lagu hoti hai.

### Profile

Name, Job title aur Phone update karke `Save profile` dabayen; `Discard` se tabdeeliyan chhor dein. Account information mein role aur email dikhte hain. Theme Dark/Light aur Start page select karne par foran save hote hain. Start page ke options Dashboard, Tasks, People, Companies, Lists, Emails, Sequences, Calls, Conversations, Meetings, Contracts, Follow-ups, Research, All Campaigns aur Reports hain. Password badalne ke liye Current password, kam az kam 8 characters wala New password aur `Change` istemaal karein. Email edit nahin hota. Avatar upar isi profile page par le jata hai.

### Notifications

Har event ke liye `In-app` aur `Email` preference chuni ja sakti hai: New prospect replies, Email activity, Completed calls, Upcoming meetings, Meeting changes, Follow-up reminders, Overdue tasks, Sequence activity, Contract updates aur System notifications. Default mein In-app on aur Email off hota hai. Tabdeeliyan `Save` se mehfooz hoti hain. UI email provider connect karne ka kehta hai, lekin mojooda backend mein event notification bhejne ya notification feed ka workflow nahin; in checkboxes ko delivery ka saboot na samjhein. Bell icon notification feed nahin kholta; woh isi preference page ko kholta hai.

### Data Grid

- `Table density`: Compact, Comfortable ya Spacious.
- `Row height`: 40 se 96 pixels ke darmiyan apni value.
- `Default page size`: 10, 25, 50 ya 100.
- People aur Companies ke liye column `Shown` checkbox aur `Up`/`Down` buttons se nazar aane wale columns aur un ki tartib badlein.
- `Save` tabdeeliyan save karta hai; `Reset to defaults` default display wapas karta hai. Pehla column hamesha visible rehta hai.

### Help & Support

Is mein Getting started aur mukhtalif modules ke liye static madad ka matn hai. Support email, phone aur hours set kar ke `Save` dabayen; yeh team ke liye support contact details hain, live support chat nahin.

### Integrations

Integration list provider ka status, account, details aur action dikhati hai. Connect karte waqt provider chunein; API key/secret ya OAuth sign-in darkar hota hai. Connected integration par `Test`, `Reconnect`, `Configure` aur `Disconnect` actions aa sakte hain. Configure mein provider-specific values, masalan sending email, assistant ID, calendar ID ya currency set hoti hai.

| Integration | Providers |
|---|---|
| Email provider | SendGrid, Resend, Mailgun, Gmail, Microsoft 365 |
| AI calling provider | Vapi, Retell |
| Calendar | Google Calendar, Microsoft Outlook |
| AI text provider | Anthropic, OpenAI |
| Phone calling | Twilio, Telnyx |
| Video meetings | Zoom, Google Meet |
| Payment provider | Stripe |

API keys aur OAuth tokens server par encrypted store hote hain, browser ko wapas nahin bheje jate. OAuth providers ke liye server owner ko provider ka client ID/secret aur callback pehle set karna hota hai. Connected ka matlab provider ne credentials/sign-in qabool kiya; sirf form bharna kafi nahin.

## 22. Help page

Sidebar ka `Help` page sawal-jawab ki accordion list hai. Sawal par click karein to jawab khulta ya band hota hai. Is mein Contacts, Outreach, Sales, Research aur Campaigns ke modules ka ta'aruf, record detail kholne, People/Companies import, table export, role ki wajah se page na dikhne aur provider disconnected hone ke aam sawalat shamil hain. Jawabat static madad hain; yahan support ticket ya live chat submit nahin hoti.

## 23. Import

Import sirf People aur Companies tables par hai.

1. `Import` dabayen.
2. CSV ya Excel `.xlsx` file chunein. File mein header row aur har record ke liye aik data row ho. Excel ki pehli sheet parhi jati hai. `Download CSV template`/`Download template` se sahi columns ki misaal lein.
3. Har file header ke samne application column chunein, ya `(ignore)` rakhein. Kuch common headers khud suggest hote hain. Zaroori `Name` ya `Company` column map karna lazmi hai.
4. `If the record already exists` mein `skip` ya `update` chunein. People ke duplicates email/phone se aur Companies ke company name/website se pehchane jate hain.
5. `Check file` dabayen. Pehle check se koi record save nahin hota. Pehli chhay rows ka formatted preview dekh kar zaroorat par har value edit karein. Email lower-case, web host aur naam ki formatting saaf ki jati hai.
6. Check ke baad `Import now` dabayen. Summary mein total, New, Updated, Skipped aur Failed counts dekhein. Kuch pehli row errors aur un ki wajah dikhai deti hai.
7. Agar failed rows hon to `Download failed rows` se wajah ke saath file lein; phir asal file theek kar ke dobara import karein.

UI ke matn mein limit 20,000 rows aur 10 MB likhi hai, jab ke backend ki mojooda had 50,000 rows aur 25 MB hai; file mein 100 se zyada columns qabool nahin. Is mismatch ki wajah se ehtiyatan dialog mein likhi chhoti limit par amal karein. CSV UTF-8 honi chahiye. Import mein aik cell ke andar kai email/phone/link values ko semicolon, `|` ya line break se alag kar sakte hain.

## 24. Export

Export har record table par dastiyab hai, agar aap ke role ko export permission ho.

1. Table par `Export` dabayen.
2. `Format` mein CSV ya XLSX chunein.
3. `All fields (not only the visible columns)` on kar ke tamam fields, warna aam tor par table columns export honge.
4. `Selected rows only` on kar ke sirf chune hue records nikalein. Isay on karne par kam az kam aik row select honi chahiye.
5. Maujooda search, filters aur sort export par bhi lagte hain.
6. `Export` dabayen; taiyar hoti file ka status/progress dikhai deta hai.

Export ki server limit 200,000 rows hai. CSV mein formula ke taur par chal sakne wali value ko spreadsheet safety ke liye mehfooz banaya jata hai.

## 25. Modules ke darmiyan data ka safar

1. **Record banana:** People, Companies, Tasks, Emails aur doosre record forms data ko apne module ki table mein save karte hain. Required fields aur field type ki validation server par hoti hai.
2. **Import:** CSV/XLSX ka data sirf People ya Companies mein aata hai. Duplicate policy ke mutabiq naya record banta, update hota ya skip hota hai.
3. **Enrichment:** People/Companies ke khali fields se list banti hai. Source profile edit karne par record mukammal ho sakta hai aur Enrichment se nikal sakta hai.
4. **Lists:** Selected People/Companies `Add to list` se compatible Contacts/Companies List mein jurete hain; list count update hota hai.
5. **Follow-up:** People record ka email Sequences enrollment ke liye istemaal hota hai. Sequence steps due hone par connected email provider ke zariye bheje jate hain. `Mark as replied` active follow-ups rokta hai.
6. **Email:** Emails page par manually banaya hua record provider ko bheja ja sakta hai. Provider ka natija status aur date mein save hota hai.
7. **Calls:** Person profile se AI call provider ko darkhwast bheji ja sakti hai; manual call alag Calls record hai.
8. **Meetings:** Manually saved Meetings Calendar aur Meetings list mein nazar aati hain. Video provider alag se join link banata hai. Calendar sync ke baghair external events yahan nahin aate.
9. **Contracts:** Contract se Milestones jure hote hain. Stripe link/payment check provider se hota hai; provider na ho to payment status sirf manual tracking hai.
10. **Company context:** Settings ki Company Details AI Assistant aur competitor research ka business context deti hain.
11. **Permissions:** Har read/write/export/admin action user ke role ke mutabiq server par bhi check hota hai; sirf button chhupana security control nahin.

## 26. CLI yani command-line tool

Repository mein `reachai` naam ka command-line tool bhi hai. Yeh screen app ke ilawa wahi server aur company data istemaal karta hai. Is se login/whoami, resource list, record list/get/create/update/delete, import/export, integrations, email send, call, domain check, sequence steps/enroll/replied, assistant, milestones, meetings aur user invites ki commands chal sakti hain. CLI ki credential file sign out par hatayi ja sakti hai. CLI ki tafseeli syntax repository ke README mein hai.

## 27. Is version mein tayyar na hone wale aham hisse

- Upar wali global search abhi kaam nahin karti; module-specific table search kaam karta hai.
- Bell icon notification inbox nahin; sirf notification preferences kholta hai.
- Inbox mein received emails aur automatic reply detection/sync nahin.
- Template message body, HTML aur plain-text preview store nahin.
- AI se sequence banana, automatic web research, competitor web search aur Data Collection chalana tayyar nahin.
- Calls ke AI Agents aur AI campaigns ke record-management screens tayyar nahin.
- Conversations ki message history/transcripts store nahin hotin.
- Booking links, public booking page aur inbound website routing rules store/run nahin hote.
- Calendar sync/availability aur CRM sync tab tak nahin jab tak un ka integration asal mein connect aur configure na ho; kuch integrations ke UI/connection ka hona mukammal two-way sync ka saboot nahin.
- Follow-up automation rules aur tafseeli per-step analytics tayyar nahin; kuch Follow-ups KPI zero placeholders hain.
- Contract work diary, feedback, activity history aur withdrawals store nahin hote.
- Research assistant web par search nahin karta; research records manually jama hote hain.
- Campaigns, Schedule aur Reports abhi generic manual record tables hain; in se sending ya report calculation khud nahin hoti.
- List detail page ka Members panel placeholder hai; roster dekhne ke liye List ka `Edit details` drawer kholen.
- Har dropdown multi-select nahin. Multi-select sirf un filters/controls mein hai jin par woh alag se banaya gaya hai.

## 28. Aam mushkilaat

- **Database URL missing:** server chalane se pehle `REACHAI_DATABASE_URL` isi PowerShell terminal mein set karein.
- **Master key ghalat:** key bilkul 64 hexadecimal characters honi chahiye; spaces, quotes ke andar extra text, ya non-hex characters na hon. Server restarts mein key na badlein.
- **Database permission/migration error:** migration chalane wale database role ko database aur schema mein required migration rights chahiye. Error ko poora parhein; migration version mismatch ko table delete kar ke hal karne ki koshish na karein.
- **Page/button nazar nahin aata:** role permissions check karein. Kuch actions tabhi dikhte hain jab user ko mutaliqa create/edit/manage/export permission ho.
- **Provider action fail:** Settings > Integrations mein status Test karein; credentials, provider par verified domain/phone aur required OAuth setup check karein. Secret dobara dekhne ke bajaye zaroorat par provider se naya key bana kar Configure/Connect karein.
- **Browser mein purani screen:** static browser assets dobara build/serve hue hain ya nahin check karein; browser hard refresh bhi karein.

