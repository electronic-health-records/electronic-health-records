/** Every word on screen, so that a page holds none and a translation has one place to go. */
export const STRINGS = {
  brand: "Intensive Care Unit",
  skip: "Skip to the content",
  mainNav: "Main",
  navHome: "Home",
  navSofa: "SOFA",
  navCamIcu: "CAM-ICU",
  navBundle: "ICU Liberation bundle",
  navAbout: "What it does not do",
  notice:
    "Not for clinical use. Pre-release software that no clinician has reviewed. Adult patients only. Do not enter real patient data.",
  homeTitle: "Intensive care scores that say when they do not know",
  homeIntro:
    "A value that was not recorded is never counted as normal, a patient who cannot be roused is never counted as free of delirium, and a bundle element nobody recorded is never counted as done.",
  unavailable:
    "The intensive care unit service could not be reached or refused the request. Nothing was calculated.",
  notRecorded: "Not recorded",
  yes: "Yes",
  no: "No",
  calculate: "Calculate",
  result: "Result",
  notNumbers: "These do not hold what they should, so nothing was calculated",
  notNumber: "Type a number in digits.",
  notWholeNumber: "Type a whole number in digits.",
  needReason: "Type the reason: it is required.",
  needRate:
    "Type a rate; type 0 for a drug that is not running. A blank is not read as zero.",
  everyRateZero:
    "A catecholamine is said to be running, but every rate is 0. Type the rate of the one running, or choose none running.",
  rateNotRunning:
    "A rate is typed here, but no catecholamine is said to be running. Choose that one is running, or clear the rate.",
  officer: "Clinical Safety Officer for this site:",
  officerUnread: "could not be read just now, so this page cannot say.",
  noOfficer:
    "none is named, so nobody has accepted the risks of using this software here.",

  sofaTitle: "Sequential Organ Failure Assessment (SOFA), original",
  sofaIntro:
    "Leave empty what was not recorded. Units are SI. Nothing is sent to a patient record, and nothing is kept. This is the original SOFA, not SOFA-2 (2025).",
  sofaFields: {
    pao2_fio2_mmhg: "PaO2/FiO2 (mmHg)",
    respiratory_support: "On respiratory support",
    platelets_10e9_per_l: "Platelets (10^9 per litre)",
    bilirubin_umol_per_l: "Bilirubin (micromoles per litre)",
    mean_arterial_pressure_mmhg: "Mean arterial pressure (mmHg)",
    catecholamines: "Catecholamines",
    dopamine: "Dopamine (micrograms per kilogram per minute)",
    dobutamine: "Dobutamine (micrograms per kilogram per minute)",
    epinephrine: "Epinephrine (micrograms per kilogram per minute)",
    norepinephrine: "Norepinephrine (micrograms per kilogram per minute)",
    glasgow_coma_scale: "Glasgow Coma Scale (3 to 15)",
    creatinine_umol_per_l: "Creatinine (micromoles per litre)",
    urine_ml_per_day: "Urine output (millilitres per day)",
  },
  catecholaminesNote:
    "Type the four rates only when a catecholamine is running.",
  catecholamineOptions: {
    none: "None running",
    given: "One or more running (then type every rate below)",
  },
  organs: {
    respiration: "Respiration",
    coagulation: "Coagulation",
    liver: "Liver",
    cardiovascular: "Cardiovascular",
    central_nervous_system: "Central nervous system",
    renal: "Renal",
  },
  organ: "Organ system",
  score: "Score",
  atLeast: "Cannot be below",
  note: "What decided it",
  notScored: "Not scored",
  total: "SOFA total",
  noTotal: "No total.",
  totalAtLeast: "The total cannot be below",

  camTitle: "CAM-ICU delirium screen",
  camIntro:
    "With the Richmond Agitation-Sedation Scale. A patient who cannot be roused to voice cannot be screened: that is not a negative.",
  camFields: {
    rass: "RASS",
    acute_change_or_fluctuation:
      "Feature 1: acute change or fluctuating course",
    inattention: "Feature 2: inattention",
    disorganised_thinking: "Feature 4: disorganised thinking",
  },
  // Pairs, not keys: an object would list 0 to 4 before the negative levels.
  rassOptions: [
    ["-5", "-5 Unarousable"],
    ["-4", "-4 Deep sedation"],
    ["-3", "-3 Moderate sedation"],
    ["-2", "-2 Light sedation"],
    ["-1", "-1 Drowsy"],
    ["0", "0 Alert and calm"],
    ["1", "+1 Restless"],
    ["2", "+2 Agitated"],
    ["3", "+3 Very agitated"],
    ["4", "+4 Combative"],
  ],
  camResults: {
    Positive: "Positive: delirium screen positive.",
    Negative: "Negative: what is known rules delirium out.",
    Unassessable:
      "Cannot be assessed: the patient cannot be roused to voice. This is not a negative. Try again later.",
    Invalid: "The RASS is outside -5 to +4, so nothing was screened.",
    Incomplete: "Incomplete: not enough is recorded to say.",
  },
  stillNeeded: "Still needed",

  bundleTitle: "ICU Liberation bundle, one day",
  bundleIntro:
    "Six elements, A to F. An element nobody recorded is counted as unrecorded, never as done. Not done and not applicable each need a reason.",
  elements: {
    a_pain: "A: Assess, prevent and manage pain",
    b_awakening_and_breathing:
      "B: Both spontaneous awakening and breathing trials",
    c_sedation_choice: "C: Choice of analgesia and sedation",
    d_delirium: "D: Delirium: assess, prevent and manage",
    e_mobility: "E: Early mobility and exercise",
    f_family: "F: Family engagement and empowerment",
  },
  reason: "Reason",
  statuses: {
    done: "Done",
    not_done: "Not done",
    not_applicable: "Not applicable",
  },
  done: "Done",
  notDone: "Not done",
  notApplicable: "Not applicable",
  unrecorded: "Unrecorded",
  dayComplete: "The day is complete.",
  dayNotComplete: "The day is not complete.",

  aboutTitle: "What it does not do",
  aboutIntro:
    "The tables the answers follow, and what is not built. No clinician has reviewed any of it.",
  tables: "Tables",
  notBuilt: "Not built",
} as const;
