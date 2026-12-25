//! The eight body parts: recovery estimates, stage descriptions and daily reads.

pub const PART_COUNT: usize = 8;
pub const STAGE_COUNT: usize = 4;
pub const READ_COUNT: usize = 7;

#[derive(Debug, PartialEq)]
pub struct Source {
    pub name: &'static str,
    pub url: &'static str,
}

#[derive(Debug)]
pub struct Read {
    pub text: &'static str,
    pub source: &'static Source,
}

#[derive(Debug)]
pub struct BodyPart {
    pub name: &'static str,
    /// Days for the remaining gap to shrink to about a third.
    pub recovery_days: f64,
    /// Share of progress lost per UK unit, as an exponential rate.
    pub sensitivity: f64,
    /// What is typically healing, one text per quarter of progress.
    pub stages: [&'static str; STAGE_COUNT],
    pub reads: [Read; READ_COUNT],
}

impl BodyPart {
    /// Stage text for a progress value from 0.0 to 1.0.
    pub fn stage(&self, progress: f64) -> &'static str {
        let index = (progress.max(0.0) * STAGE_COUNT as f64) as usize;
        self.stages[index.min(STAGE_COUNT - 1)]
    }

    /// The read for a day number. Changes every day and repeats weekly.
    pub fn read_for(&self, day: i64) -> &Read {
        &self.reads[day.rem_euclid(READ_COUNT as i64) as usize]
    }
}

static GREY_MATTER: Source = Source {
    name: "Durazzo and colleagues, Addiction Biology",
    url: "https://pubmed.ncbi.nlm.nih.gov/25170881/",
};

static TWO_WEEK_SCAN: Source = Source {
    name: "Wang and colleagues, European Addiction Research",
    url: "https://pubmed.ncbi.nlm.nih.gov/26343988/",
};

static RECOVERY_INSTITUTE: Source = Source {
    name: "Recovery Research Institute",
    url: "https://www.recoveryanswers.org/research-post/brain-recovery-over-time-abstinence-after-alcohol-use-disorder/",
};

static THINKING_SKILLS: Source = Source {
    name: "PLOS ONE systematic review, 2024",
    url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC10760842/",
};

static DRINKAWARE_BODY: Source = Source {
    name: "Drinkaware: how alcohol affects your body",
    url: "https://www.drinkaware.co.uk/alcohol-s-effects-on-the-body/how-alcohol-affects-your-body",
};

static DRINKAWARE_STOPPING: Source = Source {
    name: "Drinkaware: what to expect when you stop",
    url: "https://www.drinkaware.co.uk/advice-and-support/help-to-stop-drinking-completely/what-to-expect-when-you-stop-drinking",
};

static SLEEP_FOUNDATION: Source = Source {
    name: "Sleep Foundation",
    url: "https://www.sleepfoundation.org/nutrition/alcohol-and-sleep",
};

static CLEVELAND_SLEEP: Source = Source {
    name: "Cleveland Clinic",
    url: "https://health.clevelandclinic.org/why-you-should-limit-alcohol-before-bed-for-better-sleep",
};

static NORMAL_SLEEP: Source = Source {
    name: "Alcohol and sleep review, 2013",
    url: "https://pubmed.ncbi.nlm.nih.gov/23347102/",
};

static DRINKAWARE_DEPRESSION: Source = Source {
    name: "Drinkaware: alcohol and depression",
    url: "https://drinkaware.co.uk/facts/health-effects-of-alcohol/mental-health/alcohol-and-depression",
};

static PSYCHIATRISTS: Source = Source {
    name: "Royal College of Psychiatrists",
    url: "https://www.rcpsych.ac.uk/mental-health/problems-disorders/alcohol-and-depression",
};

static MENTAL_HEALTH_FOUNDATION: Source = Source {
    name: "Mental Health Foundation",
    url: "https://www.mentalhealth.org.uk/explore-mental-health/a-z-topics/alcohol-and-mental-health",
};

static HSE_FEELING_DOWN: Source = Source {
    name: "HSE: feeling down after drinking",
    url: "https://www2.hse.ie/living-well/alcohol/health/mental-health/feeling-down-after-drinking-too-much/",
};

static WELLBEING_COHORT: Source = Source {
    name: "Canadian Medical Association Journal, 2019",
    url: "https://www.cmaj.ca/content/191/27/E753.abstract",
};

static REDUCTION_REVIEW: Source = Source {
    name: "Addiction Biology systematic review, 2017",
    url: "https://pubmed.ncbi.nlm.nih.gov/27353220/",
};

static GUT_BARRIER: Source = Source {
    name: "Leclercq and colleagues, PNAS",
    url: "https://pubmed.ncbi.nlm.nih.gov/25288760/",
};

static BLOOD_PRESSURE: Source = Source {
    name: "Lancet Public Health meta-analysis, 2017",
    url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC6118407/",
};

static AF_TRIAL: Source = Source {
    name: "New England Journal of Medicine, 2020",
    url: "https://pubmed.ncbi.nlm.nih.gov/31893513/",
};

static ONE_MONTH_OFF: Source = Source {
    name: "Mehta and colleagues, BMJ Open",
    url: "https://pubmed.ncbi.nlm.nih.gov/29730627/",
};

static HEART_MUSCLE: Source = Source {
    name: "European Heart Journal abstract",
    url: "https://esc365.escardio.org/journal/2769",
};

static DRINKAWARE_HEART: Source = Source {
    name: "Drinkaware: alcohol and the heart",
    url: "https://www.drinkaware.co.uk/facts/health-effects-of-alcohol/alcohol-related-diseases-and-illnesses/alcohol-and-the-heart",
};

static HSE_BENEFITS: Source = Source {
    name: "HSE: benefits of cutting down",
    url: "https://www2.hse.ie/living-well/alcohol/health/improve-your-health/benefits-of-cutting-down-giving-up/",
};

static NHS_LIVER: Source = Source {
    name: "NHS: alcohol-related liver disease",
    url: "https://www.nhs.uk/conditions/alcohol-related-liver-disease-arld/",
};

static NHS_LIVER_TREATMENT: Source = Source {
    name: "NHS: liver disease treatment",
    url: "https://www.nhs.uk/conditions/alcohol-related-liver-disease-arld/treatment/",
};

static NHS_WALES_LIVER: Source = Source {
    name: "NHS 111 Wales",
    url: "https://111.wales.nhs.uk/encyclopaedia/a/article/alcoholrelatedliverdisease/",
};

static LEEDS_LIVER: Source = Source {
    name: "Leeds Teaching Hospitals NHS Trust",
    url: "https://www.leedsth.nhs.uk/patients/resources/alcohol-and-your-liver/",
};

static LIVER_TRUST: Source = Source {
    name: "British Liver Trust",
    url: "https://britishlivertrust.org.uk/information-and-support/liver-conditions/alcohol-related-liver-disease/",
};

static RTE_LIVER: Source = Source {
    name: "RTÉ Brainstorm",
    url: "https://www.rte.ie/brainstorm/2024/0214/1432208-liver-alcohol-damage-disease-health",
};

static GUT_WEEK: Source = Source {
    name: "Intestinal permeability study, 2021",
    url: "https://www.ncbi.nlm.nih.gov/pmc/articles/PMC8153596/",
};

static GUT_TABLE: Source = Source {
    name: "Summary of the Leclercq studies",
    url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC5860274/table/agx024TB4",
};

static DRINKAWARE_STOMACH: Source = Source {
    name: "Drinkaware: alcohol and your stomach",
    url: "https://www.drinkaware.co.uk/facts/health-effects-of-alcohol/effects-on-the-body/is-alcohol-harming-your-stomach",
};

static GUTS_CHARITY: Source = Source {
    name: "Guts UK",
    url: "https://gutscharity.org.uk/advice-and-information/health-and-lifestyle/alcohol-the-digestive-system/",
};

static GUT_MICROBES: Source = Source {
    name: "News-Medical, reporting a PLOS ONE study",
    url: "https://www.news-medical.net/news/20240614/Short-term-alcohol-abstinence-worsens-gut-health-in-alcohol-use-disorder-patients.aspx",
};

static BINGE_IMMUNITY: Source = Source {
    name: "Afshar and colleagues, Alcohol",
    url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC4314366/",
};

static IMMUNE_OVERVIEW: Source = Source {
    name: "Alcohol Research, NIAAA",
    url: "https://arcr.niaaa.nih.gov/alcohol-and-immune-system/alcohol-and-immune-system-editors-note",
};

static PNEUMONIA: Source = Source {
    name: "BMJ Open meta-analysis, 2018",
    url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC6112384/",
};

static LUNG_DEFENCES: Source = Source {
    name: "Alcohol Research, NIAAA: lungs",
    url: "https://arcr.niaaa.nih.gov/volume/45/1/alcohols-effects-lung-and-lung-disease",
};

static FRAMINGHAM: Source = Source {
    name: "Framingham Heart Study paper",
    url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC13431922/",
};

static DRINKAWARE_LOOKS: Source = Source {
    name: "Drinkaware: alcohol and your appearance",
    url: "https://www.drinkaware.co.uk/check-the-facts/health-effects-of-alcohol/appearance/how-alcohol-affects-your-appearance/",
};

static HSE_LOOKS: Source = Source {
    name: "HSE: alcohol and your looks",
    url: "https://www2.hse.ie/living-well/alcohol/health/how-alcohol-can-affect-everyday-life/your-looks/",
};

static DERMATOLOGISTS: Source = Source {
    name: "American Academy of Dermatology",
    url: "https://www.aad.org/public/diseases/rosacea/insider/drinking",
};

static NHS_DRINK_LESS: Source = Source {
    name: "NHS Better Health",
    url: "https://www.nhs.uk/better-health/drink-less/",
};

const fn read(source: &'static Source, text: &'static str) -> Read {
    Read { text, source }
}

/// `recovery_days` follows published timelines loosely and `sensitivity` is a
/// design choice. Neither is a medical measurement.
pub static PARTS: [BodyPart; PART_COUNT] = [
    BodyPart {
        name: "Brain",
        recovery_days: 90.0,
        sensitivity: 0.03,
        stages: [
            "Early repair often starts here, though concentration can still feel patchy.",
            "Brain tissue tends to regain volume fastest in this early stretch.",
            "Attention and memory often get steadier as repair carries on.",
            "Planning, focus and memory have often had time to recover much of their range.",
        ],
        reads: [
            read(
                &GREY_MATTER,
                "In people treated for alcohol dependence, grey matter grew faster in the first month without alcohol than in the months after.",
            ),
            read(
                &TWO_WEEK_SCAN,
                "Scans of 49 people with alcohol dependence showed some brain regions had partly regained thickness after two weeks without alcohol.",
            ),
            read(
                &RECOVERY_INSTITUTE,
                "After about 7 months without alcohol, people in one small treatment study matched non-dependent people for thickness in 24 of 34 brain regions.",
            ),
            read(
                &THINKING_SKILLS,
                "A review of 16 studies of alcohol use disorder found most thinking skills measured returned to the normal range within 6 to 12 months.",
            ),
            read(
                &THINKING_SKILLS,
                "Basic processing speed was among the first skills to return in a review of people recovering from alcohol use disorder.",
            ),
            read(
                &GREY_MATTER,
                "White matter, the brain's wiring, grew at a steady pace over 7.5 months in people who had stopped drinking after treatment.",
            ),
            read(
                &GREY_MATTER,
                "In one study of people treated for alcohol dependence, older smokers regained less grey matter than older non-smokers.",
            ),
        ],
    },
    BodyPart {
        name: "Sleep",
        recovery_days: 60.0,
        sensitivity: 0.08,
        stages: [
            "Nights can feel broken at first, and that often settles with time.",
            "Sleep quality often begins to pick up around this stage.",
            "Nights tend to become more settled, with fewer wake-ups.",
            "Sleep is often deeper and more refreshing by this stage.",
        ],
        reads: [
            read(
                &DRINKAWARE_BODY,
                "Alcohol can make it easier to drop off, but it lowers the quality of your sleep by cutting into the restorative REM phase.",
            ),
            read(
                &DRINKAWARE_STOPPING,
                "Sleep can still feel disrupted in the first week without alcohol, but its quality often starts to improve within 3 to 7 days.",
            ),
            read(
                &DRINKAWARE_STOPPING,
                "One to three months after stopping, sleep is often deeper and more refreshing.",
            ),
            read(
                &SLEEP_FOUNDATION,
                "Alcohol relaxes the muscles in your throat, which can make snoring and sleep apnoea worse.",
            ),
            read(
                &CLEVELAND_SLEEP,
                "Each time alcohol wakes you in the night, it can send you back to the light stage of sleep and cut into REM sleep.",
            ),
            read(
                &NORMAL_SLEEP,
                "A review of sleep studies found that alcohol delayed the first spell of REM sleep at every dose tested.",
            ),
            read(
                &NORMAL_SLEEP,
                "Alcohol deepens sleep in the first half of the night, but high doses reduce the total amount of REM sleep.",
            ),
        ],
    },
    BodyPart {
        name: "Mood",
        recovery_days: 28.0,
        sensitivity: 0.05,
        stages: [
            "Mood can swing early on, and feeling flat or on edge is common.",
            "Low mood and worry often begin to ease around this stage.",
            "Many people feel calmer and more even by this stage.",
            "Mood tends to be steadier. If it is still low, a GP can help.",
        ],
        reads: [
            read(
                &DRINKAWARE_DEPRESSION,
                "People with depression often find that four weeks without any alcohol makes a clear difference to how they feel.",
            ),
            read(
                &PSYCHIATRISTS,
                "The Royal College of Psychiatrists says you might start to feel better, in body and mind, after a few weeks of not drinking.",
            ),
            read(
                &MENTAL_HEALTH_FOUNDATION,
                "Alcohol's calming effect is short-lived. As it wears off, chemical changes in the brain can bring on more negative feelings.",
            ),
            read(
                &HSE_FEELING_DOWN,
                "Alcohol raises the activity of serotonin and dopamine. As it leaves your system their levels drop, which can lead to low mood or anxiety.",
            ),
            read(
                &HSE_FEELING_DOWN,
                "The anxious dread some people feel the day after drinking has names: \"the fear\", or \"hangxiety\".",
            ),
            read(
                &WELLBEING_COHORT,
                "In a large study in Hong Kong and the US, women who drank moderately and then gave up reported better mental wellbeing over four years.",
            ),
            read(
                &REDUCTION_REVIEW,
                "A review of 63 studies linked drinking less, or not at all, with fewer symptoms of anxiety and depression among people drinking at harmful levels.",
            ),
        ],
    },
    BodyPart {
        name: "Heart",
        recovery_days: 45.0,
        sensitivity: 0.04,
        stages: [
            "Blood pressure often starts to ease once alcohol is out of the picture.",
            "Blood pressure tends to keep settling through this stage.",
            "The heart is often working under less strain by now.",
            "Lower blood pressure tends to mean less strain on the heart over time.",
        ],
        reads: [
            read(
                &BLOOD_PRESSURE,
                "Pooled results from 36 trials show that cutting back on alcohol lowers blood pressure, with bigger cuts bringing bigger falls.",
            ),
            read(
                &BLOOD_PRESSURE,
                "Among people who had six or more drinks a day, cutting back lowered systolic blood pressure by about 5.5 mmHg on average.",
            ),
            read(
                &ONE_MONTH_OFF,
                "In 94 moderate to heavy drinkers who took a month off alcohol, systolic blood pressure fell by about 7%.",
            ),
            read(
                &AF_TRIAL,
                "In a trial of 140 drinkers with atrial fibrillation, it came back in 53% of those asked to stop drinking and 73% of those who carried on.",
            ),
            read(
                &HEART_MUSCLE,
                "In alcohol-related heart muscle disease, the share of blood pumped per beat rose from 28% to 47% in a year for abstainers in one study, and to 40% for others.",
            ),
            read(
                &DRINKAWARE_HEART,
                "Binge drinking can set off an irregular heartbeat, known as \"holiday heart syndrome\".",
            ),
            read(
                &HSE_BENEFITS,
                "Over the long term, cutting down on alcohol lowers your risk of high blood pressure and stroke.",
            ),
        ],
    },
    BodyPart {
        name: "Liver",
        recovery_days: 30.0,
        sensitivity: 0.04,
        stages: [
            "The liver often begins to clear stored fat once alcohol stops arriving.",
            "Liver fat tends to keep falling through this stage.",
            "Early fatty changes have often eased a good deal by now.",
            "Early fatty changes have often cleared, though scarring can remain.",
        ],
        reads: [
            read(
                &NHS_LIVER_TREATMENT,
                "If drinking has only caused a build-up of fat in the liver, the liver can usually recover once you stop.",
            ),
            read(
                &LEEDS_LIVER,
                "Liver fat can drop within a few weeks of stopping alcohol.",
            ),
            read(
                &LIVER_TRUST,
                "The British Liver Trust describes the liver as the only internal organ that can repair itself.",
            ),
            read(
                &NHS_LIVER,
                "Alcohol-related liver disease has three stages: fatty liver, alcohol-related hepatitis and cirrhosis.",
            ),
            read(
                &NHS_WALES_LIVER,
                "Liver damage from mild alcohol-related hepatitis is usually reversible if you stop drinking for good.",
            ),
            read(
                &NHS_WALES_LIVER,
                "Cirrhosis cannot usually be reversed, but stopping drinking straight away can prevent more damage and increase life expectancy.",
            ),
            read(
                &RTE_LIVER,
                "A fatty liver can begin to recover after only two to three weeks without alcohol.",
            ),
        ],
    },
    BodyPart {
        name: "Stomach & gut",
        recovery_days: 14.0,
        sensitivity: 0.06,
        stages: [
            "The stomach lining often gets its first real rest from irritation here.",
            "Heartburn and irritation tend to ease around this stage.",
            "The gut wall often becomes a stronger barrier by this stage.",
            "The gut wall has often recovered well, while gut bacteria may take longer.",
        ],
        reads: [
            read(
                &GUT_TABLE,
                "In people with alcohol dependence whose gut had become leaky, the gut wall had fully recovered after three weeks without alcohol.",
            ),
            read(
                &GUT_WEEK,
                "In people with alcohol-related liver disease, signs of a healthier gut wall appeared after just one week without alcohol.",
            ),
            read(
                &GUT_BARRIER,
                "A leaky gut is not a given: in one study of 60 people with alcohol dependence, 26 had one and 34 did not.",
            ),
            read(
                &DRINKAWARE_STOMACH,
                "Alcohol can inflame the stomach lining, either after one heavy session or through longer-term drinking. This is called gastritis.",
            ),
            read(
                &GUTS_CHARITY,
                "Alcohol relaxes the ring of muscle at the bottom of your food pipe, which lets stomach acid creep back up.",
            ),
            read(
                &DRINKAWARE_STOMACH,
                "Some evidence suggests alcoholic drinks can make your stomach produce more acid than usual.",
            ),
            read(
                &GUT_MICROBES,
                "Gut bacteria may need patience: in one study of people with alcohol use disorder, a short break from alcohol did not improve them.",
            ),
        ],
    },
    BodyPart {
        name: "Immune system",
        recovery_days: 14.0,
        sensitivity: 0.06,
        stages: [
            "Immune cells often start to rebalance once alcohol has cleared.",
            "Defences against everyday infections tend to pick up around this stage.",
            "Immune function has often improved noticeably by this stage.",
            "Your defences have often had time to recover much of their strength.",
        ],
        reads: [
            read(
                &BINGE_IMMUNITY,
                "In 15 healthy volunteers, one binge first raised infection-fighting cells in the blood. Within two hours they had fallen, and stayed low at five.",
            ),
            read(
                &DRINKAWARE_STOPPING,
                "Immune function improves after about three to four weeks without alcohol.",
            ),
            read(
                &DRINKAWARE_BODY,
                "Long-term alcohol misuse can weaken your immune system and leave you more open to serious infections.",
            ),
            read(
                &IMMUNE_OVERVIEW,
                "Heavy drinking has been linked to slower and less complete recovery from infections and injuries, including poor wound healing.",
            ),
            read(
                &PNEUMONIA,
                "Across many studies, each extra 10 to 20 g of alcohol a day was linked to an 8% higher risk of catching pneumonia.",
            ),
            read(
                &LUNG_DEFENCES,
                "Alcohol misuse weakens the cells that guard your lungs, including the ones that swallow up germs in the air sacs.",
            ),
            read(
                &FRAMINGHAM,
                "Older research found that immune markers in former drinkers began to return to normal after a long time without alcohol.",
            ),
        ],
    },
    BodyPart {
        name: "Skin",
        recovery_days: 10.0,
        sensitivity: 0.05,
        stages: [
            "Skin often starts to hold on to more moisture once alcohol stops.",
            "Dullness and puffiness tend to fade around this stage.",
            "Skin often looks brighter and less dry by this stage.",
            "Many of the visible effects of alcohol have often faded by now.",
        ],
        reads: [
            read(
                &DRINKAWARE_LOOKS,
                "Alcohol dehydrates your body, including your skin, and it happens every time you drink.",
            ),
            read(
                &DRINKAWARE_LOOKS,
                "Many of the effects alcohol has on your appearance can be reversed by drinking less.",
            ),
            read(
                &HSE_LOOKS,
                "Dry skin wrinkles more quickly and can look dull and grey, and alcohol makes your skin lose fluid.",
            ),
            read(
                &HSE_LOOKS,
                "Alcohol can trigger flare-ups of skin conditions such as rosacea, eczema and psoriasis.",
            ),
            read(
                &DERMATOLOGISTS,
                "In a study of women, the risk of developing rosacea rose with the amount of alcohol they drank.",
            ),
            read(
                &DRINKAWARE_LOOKS,
                "Dehydrated skin may be more prone to some types of eczema.",
            ),
            read(
                &NHS_DRINK_LESS,
                "Better-looking skin is one of the short-term benefits the NHS lists for drinking less.",
            ),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_read_is_unique_and_sourced() {
        let mut texts = HashSet::new();
        for part in &PARTS {
            for read in &part.reads {
                assert!(texts.insert(read.text), "repeated: {}", read.text);
                assert!(!read.source.name.is_empty(), "{}", read.text);
                assert!(read.source.url.starts_with("https://"), "{}", read.text);
            }
        }
        assert_eq!(texts.len(), PART_COUNT * READ_COUNT);
    }

    #[test]
    fn texts_fit_the_layout() {
        for part in &PARTS {
            for stage in part.stages {
                assert!((20..=110).contains(&stage.chars().count()), "{stage}");
            }
            for read in &part.reads {
                assert!(
                    (40..=170).contains(&read.text.chars().count()),
                    "{}",
                    read.text
                );
            }
        }
    }

    #[test]
    fn stages_change_every_quarter() {
        for part in &PARTS {
            let unique: HashSet<_> = part.stages.iter().collect();
            assert_eq!(unique.len(), STAGE_COUNT);
            for (progress, index) in [
                (-1.0, 0),
                (0.0, 0),
                (0.24, 0),
                (0.25, 1),
                (0.5, 2),
                (0.75, 3),
                (1.0, 3),
            ] {
                assert_eq!(part.stage(progress), part.stages[index], "{progress}");
            }
        }
    }

    #[test]
    fn reads_change_daily_and_repeat_weekly() {
        for part in &PARTS {
            for day in -10..10 {
                assert_ne!(part.read_for(day).text, part.read_for(day + 1).text);
                assert_eq!(part.read_for(day).text, part.read_for(day + 7).text);
            }
        }
    }

    #[test]
    fn estimates_are_usable() {
        for part in &PARTS {
            assert!(
                part.recovery_days > 0.0 && part.sensitivity > 0.0,
                "{}",
                part.name
            );
        }
    }
}
