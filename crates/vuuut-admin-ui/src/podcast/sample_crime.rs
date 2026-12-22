//! *The Quiet Mile*: a true crime show for the podcast sample and the
//! Sidetone theme's demo. Fourteen short cases over two seasons, a trailer
//! and a members-only bonus, two hosts, three guests, eight reviews. Every
//! case, place and person in it is invented.
//!
//! Episode lengths are the real lengths of the SoundHelix tracks they play,
//! so the player's times are right.

use super::*;

const PEOPLE: &[Person] = &[
    Person { name: "Elias Kerr", title: "Host", photo: "1522075469751-3a6694fb2f61",
        bio: "Elias spent nine years on the night desk of a regional paper, where the cases nobody followed up on landed in his tray. The Quiet Mile started as a folder of those." },
    Person { name: "Nora Vance", title: "Producer and co-host", photo: "1614283233556-f35b0c801ef1",
        bio: "Nora finds the files, makes the calls and rides along with the tape recorder. Before radio she catalogued court records for a county archive." },
    Person { name: "Dr Amara Osei", title: "Forensic linguist", photo: "1531123897727-8f129e1688ce",
        bio: "Amara reads letters, notes and transcripts for the courts, and can usually tell when two of them had the same author." },
    Person { name: "Frank Delaney", title: "Retired detective sergeant", photo: "1504257432389-52343af06ae3",
        bio: "Frank worked missing persons for twenty-six years. He still answers letters about four of his cases." },
    Person { name: "Ines Calloway", title: "Investigative reporter", photo: "1438761681033-6461ffad8d80",
        bio: "Ines covers cold cases and the paperwork that keeps them cold." },
];

const EPISODES: &[Ep] = &[
    Ep { title: "Introducing The Quiet Mile", season: 1, number: 0, kind: "trailer", access: "public", days_ago: 122, song: 6, secs: 280, guest: None, featured: false, art: "1478737270239-2f02b77fc618",
        summary: "One case a week, told in the time it takes to drive home.",
        notes: &["Elias Kerr and Nora Vance introduce the show: where the cases come from, how they check them, and why every episode ends with the question the file never answered."], chapters: &[] },
    Ep { title: "The door was open", season: 1, number: 1, kind: "full", access: "public", days_ago: 115, song: 1, secs: 372, guest: None, featured: true, art: "1516410529446-2c777cb7366d",
        summary: "A car is found on a country road with the engine running and the radio on. The driver has been gone four minutes.",
        notes: &["A farmer rounds a bend outside Corrow and finds a blue estate car in the middle of the lane. The driver's door is open, the kettle flask on the seat is still hot, and there is nobody for a mile in either direction.", "## What we know", "- The call to the police was logged at 6:52 in the morning [1:35]", "- The radio was tuned to a station that does not reach that valley", "- One set of footprints goes to the verge, and stops"],
        chapters: &[(0, "The lane at Corrow"), (95, "Four minutes"), (210, "The radio"), (318, "What the file leaves out")] },
    Ep { title: "Hollow Pines", season: 1, number: 2, kind: "full", access: "public", days_ago: 108, song: 2, secs: 425, guest: Some(3), featured: false, art: "1448375240586-882707db888b",
        summary: "Two hundred volunteers walked the same forest for nine days. On the tenth, a dog found a coat, dry, folded and hanging from a branch.",
        notes: &["Frank Delaney ran the search at Hollow Pines. He tells Elias what it is like to call one off, and why he went back alone every October.", "## Mentioned in this episode", "- The search grid, and the square that was walked twice", "- The coat, and who folded it that way"],
        chapters: &[(0, "Day one"), (80, "The grid"), (232, "A dry coat"), (360, "Frank goes back")] },
    Ep { title: "Letters from nobody", season: 1, number: 3, kind: "full", access: "public", days_ago: 101, song: 3, secs: 344, guest: Some(2), featured: true, art: "1455390582262-044cdead277a",
        summary: "For eleven years a widow received a letter on her husband's birthday. They were kind, well spelled and not from anyone she knew.",
        notes: &["Dr Amara Osei read all eleven letters in one afternoon. By the fourth she knew something about the writer that the family did not.", "## In this episode", "- How a comma gave the writer away [2:10]", "- What handwriting can prove, and what it can't"],
        chapters: &[(0, "The first envelope"), (74, "Eleven birthdays"), (130, "Reading a comma"), (286, "The last letter")] },
    Ep { title: "The 23:40 to Halden", season: 1, number: 4, kind: "full", access: "public", days_ago: 94, song: 4, secs: 302, guest: None, featured: false, art: "1515165562839-978bbcf18277",
        summary: "He bought a ticket, boarded the train and was seen by the guard at every stop but the last.",
        notes: &["There are no stations between Saltmere and Halden, and no reason for a train to slow down. The guard's log says that on the ninth of March it did, for eleven seconds."],
        chapters: &[(0, "Platform two"), (66, "The guard's log"), (190, "Eleven seconds")] },
    Ep { title: "Forty minutes of rain", season: 1, number: 5, kind: "full", access: "public", days_ago: 87, song: 5, secs: 353, guest: None, featured: false, art: "1428592953211-077101b2021b",
        summary: "A robbery with six witnesses, and six descriptions of a man who was dry.",
        notes: &["Everyone in the post office agreed on the time, the voice and the coat. It took a trainee three weeks to notice the thing they all mentioned and nobody had asked about."],
        chapters: &[(0, "Closing time"), (92, "Six witnesses"), (240, "The dry man")] },
    Ep { title: "The library card", season: 1, number: 6, kind: "full", access: "public", days_ago: 80, song: 7, secs: 420, guest: Some(4), featured: true, art: "1505664194779-8beaceb93744",
        summary: "Somebody kept borrowing books on a dead man's card, one at a time, always returned a day early.",
        notes: &["Ines Calloway pulled eight years of lending records and put them in order. The titles, read down the page, were not random.", "## The reading list", "- A field guide to river birds", "- A history of the Arden estate", "- The tide tables for the year he disappeared"],
        chapters: &[(0, "Overdue"), (101, "Eight years of records"), (255, "Reading down the page"), (390, "Returned")] },
    Ep { title: "What the lake gave back", season: 1, number: 7, kind: "full", access: "public", days_ago: 73, song: 8, secs: 325, guest: Some(3), featured: false, art: "1509773896068-7fd415d91e2e",
        summary: "In the driest summer on record the water dropped four metres. The boat was there. So was a second one.",
        notes: &["Frank had been told for twenty years that there was no boat. He was on the bank when they brought it up, and he was the one who saw the name painted on the other."],
        chapters: &[(0, "The drought"), (88, "Four metres down"), (214, "The second boat")] },
    Ep { title: "Season one: your questions", season: 1, number: 0, kind: "bonus", access: "members", days_ago: 66, song: 9, secs: 389, guest: None, featured: false, art: "1531651008558-ed1740375b39",
        summary: "For members: Elias and Nora go back through the season's letters, corrections and one very good theory.",
        notes: &["You sent more than four hundred messages about season one. We read the corrections first, then the theories, then the one from a listener in Halden who was on the train."], chapters: &[] },
    Ep { title: "The last taxi out", season: 2, number: 8, kind: "full", access: "public", days_ago: 50, song: 10, secs: 527, guest: None, featured: false, art: "1519638399535-1b036603ac77",
        summary: "The meter ran for three hours. The cab never left the street.",
        notes: &["Season two opens in the city, on a road with eleven cameras and one blind spot. Nora sits in the driver's seat and times it.", "## Correction", "- We say the garage closed at two. It closed at half past one."],
        chapters: &[(0, "Season two"), (75, "The meter"), (260, "Eleven cameras"), (430, "Nora drives it")] },
    Ep { title: "Site fourteen", season: 2, number: 9, kind: "full", access: "public", days_ago: 43, song: 11, secs: 551, guest: Some(4), featured: true, art: "1478131143081-80f7f84ca84d",
        summary: "Five friends went camping and four came home, each certain that there had only ever been four of them.",
        notes: &["Ines interviewed all four, separately, on the same day. She plays us the tapes, and then the voicemail none of them remembered leaving [6:20]."],
        chapters: &[(0, "The booking"), (122, "Four interviews"), (380, "The voicemail"), (500, "Five sleeping bags")] },
    Ep { title: "The classified ad", season: 2, number: 10, kind: "full", access: "public", days_ago: 36, song: 12, secs: 513, guest: Some(2), featured: false, art: "1504711434969-e33886168f5c",
        summary: "Every first Friday for six years, the same eleven words ran in the back of the paper. Then one Friday there were twelve.",
        notes: &["Elias remembers typesetting it. Amara explains what an extra word costs, and what it is worth."],
        chapters: &[(0, "Eleven words"), (140, "Who paid"), (333, "The twelfth word")] },
    Ep { title: "The caretaker of Arden", season: 2, number: 11, kind: "full", access: "public", days_ago: 29, song: 13, secs: 470, guest: None, featured: false, art: "1514539079130-25950c84af65",
        summary: "The estate had been empty since the war. The caretaker was paid until last spring.",
        notes: &["Nobody at the bank could say who had set up the payments. Nora spends a day in the archive where she used to work, and finds the man's name in her own handwriting."],
        chapters: &[(0, "The gate"), (118, "Paid monthly"), (301, "Nora's handwriting")] },
    Ep { title: "The camera in the hall", season: 2, number: 12, kind: "full", access: "public", days_ago: 22, song: 14, secs: 516, guest: None, featured: true, art: "1520697830682-bbb6e85e2b0b",
        summary: "A family installs a doorbell camera. For a month it records somebody leaving who never came in.",
        notes: &["Thirty-one clips, all at ten past three. We watched every one of them, then we watched them again with the sound on [4:05]."],
        chapters: &[(0, "Ten past three"), (90, "Thirty-one clips"), (245, "With the sound on"), (440, "The house next door")] },
    Ep { title: "Below the weir", season: 2, number: 13, kind: "full", access: "public", days_ago: 15, song: 15, secs: 438, guest: Some(3), featured: false, art: "1475070929565-c985b496cb9f",
        summary: "An angler reeled in a wedding ring, engraved with a date that was still two years away.",
        notes: &["Frank says there is always a dull explanation, and that you should look for it first. He looked for a year.", "## Mentioned in this episode", "- The jeweller's order book", "- The date, and what happened on it"],
        chapters: &[(0, "A Sunday catch"), (110, "The order book"), (290, "Two years later")] },
    Ep { title: "The mile marker", season: 2, number: 14, kind: "full", access: "public", days_ago: 1, song: 16, secs: 483, guest: Some(4), featured: true, art: "1485236715568-ddc5ee6ca227",
        summary: "Three drivers, three decades, one stretch of road. Each of them called home from the same phone box, which was taken out in 1989.",
        notes: &["We go back to the lane from the very first episode, because a listener sent us a photograph of it. Ines Calloway checked the phone records. Then she checked them again. The second call is the one to listen for [3:18].", "## Show notes", "The road has no name on the map. People in Corrow call it the quiet mile, and so, for the last year, have we. The marker in the photograph is stone, knee high, and gives the distance to a village that was flooded for the reservoir.", "Two of the three drivers are still living. Neither knew about the other until we rang.", "## In this episode", "- The photograph, and the listener who took it", "- Three calls: 1991, 2003 and 2014", "- What the phone company still had on paper", "- Why the first episode was wrong about the radio"],
        chapters: &[(0, "A photograph"), (62, "The box that wasn't there"), (198, "The second call"), (322, "Two phone calls of our own"), (440, "The quiet mile")] },
];

const TRANSCRIPT: &str = "WEBVTT\n\n00:00:00.000 --> 00:00:07.000\n<v Elias Kerr>This is The Quiet Mile. I'm Elias Kerr. A fortnight ago a listener sent us a photograph of a road.\n\n00:00:07.000 --> 00:00:14.000\n<v Nora Vance>And I said, that's our road. That's the lane from the very first episode.\n\n00:01:02.000 --> 00:01:12.000\n<v Ines Calloway>So there was a phone box here. It was taken out in the spring of 1989. I have the work order, and I have the man who signed it.\n\n00:03:18.000 --> 00:03:29.000\n<v Ines Calloway>This is the second call. It lasts nineteen seconds. The number it came from had been out of service for fourteen years.\n\n00:05:22.000 --> 00:05:31.000\n<v Nora Vance>We rang both of them on the same afternoon. The first thing each of them asked was whether we'd found the others.\n\n00:07:20.000 --> 00:07:30.000\n<v Elias Kerr>There's a stone at the side of that road, about knee high. It gives the distance to a village that isn't there any more.";

const REVIEWS: &[(&str, i64, &str, &str, &str)] = &[
    (
        "Marguerite Lowe",
        5,
        "I sat in the driveway to finish it",
        "Eight minutes, and I still think about the coat in the tree. Nobody else tells a story this short this well.",
        "apple",
    ),
    (
        "nightshift_tom",
        5,
        "Made for the drive home",
        "I listen on the way back from work and take the long road when there's an episode left.",
        "spotify",
    ),
    (
        "Priyanka S.",
        5,
        "Careful with real grief",
        "They never play it for shocks. You can hear that they rang the families first and asked.",
        "apple",
    ),
    (
        "Owen Hartley",
        4,
        "Site fourteen. That's the review.",
        "Start there. Turn the lights on afterwards. I only wish the episodes were longer.",
        "email",
    ),
    (
        "deadletteroffice",
        5,
        "Best ending lines in radio",
        "Every one closes on the question the file never answered, and then it just stops. Perfect.",
        "apple",
    ),
    (
        "Clara Whitcombe",
        5,
        "Frank deserves his own show",
        "The retired detective who goes back to the forest every October had me in tears on a bus.",
        "spotify",
    ),
    (
        "J. Moreau",
        5,
        "Tiny and well made",
        "Beautiful sound, no filler, no shouting about mattresses. It respects your evening.",
        "email",
    ),
    (
        "Sana Iqbal",
        5,
        "My sister and I listen together",
        "She's in Lahore and I'm in Leeds. We press play at the same time every Wednesday.",
        "apple",
    ),
];

const REQUESTS: &[(&str, &str, &str, &str)] = &[
    ("question", "Harriet Bell", "The radio in episode one", "I grew up near Corrow. If the car was on the ridge and not in the lane, you could just about get that station in winter. Has anybody checked the weather that morning?"),
    ("guest", "Martin Ashe", "Thirty years of river rescue", "I ran a volunteer river rescue team until last year and have two cases I've never been able to put down. Happy to talk on tape."),
];

pub(super) fn sample() -> Sample {
    let sponsor = |name: &str, tagline: &str, code: &str| rules::SponsorInput {
        name: name.into(),
        tagline: tagline.into(),
        url: "https://example.com/".into(),
        promo_code: code.into(),
        active: true,
        ..Default::default()
    };
    Sample {
        show: rules::ShowInput {
            title: "The Quiet Mile".into(),
            subtitle: "One unsolved case, told in the time it takes to drive home. New episodes every Wednesday.".into(),
            description: "Elias Kerr spent nine years on a newspaper's night desk, collecting the cases nobody followed up on. With producer Nora Vance he goes back to the files, the roads and the people who were there.\n\nEvery episode is one case and under ten minutes long. Every case is fictional.".into(),
            artwork: format!("{IMG}1516410529446-2c777cb7366d?w=1400&h=1400&fit=crop"),
            author: "Elias Kerr & Nora Vance".into(),
            owner_name: "Elias Kerr".into(),
            owner_email: "hello@example.com".into(),
            category: "True Crime".into(),
            language: "en".into(),
            show_type: "episodic".into(),
            copyright: "© 2026 The Quiet Mile".into(),
            links: [
                ("apple", "https://podcasts.apple.com/"),
                ("spotify", "https://open.spotify.com/"),
                ("youtube", "https://www.youtube.com/"),
                ("overcast", "https://overcast.fm/"),
                ("pocketcasts", "https://pocketcasts.com/"),
            ]
            .map(|(k, u)| (k.to_string(), u.to_string()))
            .to_vec(),
            tint: "green".into(),
            status: "active".into(),
            ..Default::default()
        },
        people: PEOPLE,
        hosts: 2,
        sponsors: [
            sponsor("Lantern & Loom", "Blankets for people who stay up too late", "QUIET15"),
            sponsor("Fieldnote Paper", "Notebooks that open flat and stay open", "MILE10"),
        ],
        episodes: EPISODES,
        audio_bytes_per_second: 24_000,
        transcript: (14, TRANSCRIPT),
        reviews: REVIEWS,
        requests: REQUESTS,
    }
}
