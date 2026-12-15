//! Curated starter material for Honeycomb's Scripture Library.
//!
//! This is deliberately a small, reviewable seed set. It is NOT the complete
//! 7,487-promise catalogue and does not claim that the historical count is
//! universally accepted. Scripture quotations below use the public-domain KJV.

pub struct Promise {
    pub reference: &'static str,
    pub recipient: &'static str,
    pub topic: &'static str,
    pub text: &'static str,
    pub context: &'static str,
    pub summary: &'static str,
}

pub const PROMISES: &[Promise] = &[
    Promise {
        reference: "Genesis 9:11",
        recipient: "Noah and his descendants; the covenant is described as extending to every living creature",
        topic: "Covenant and preservation",
        text: "And I will establish my covenant with you; neither shall all flesh be cut off any more by the waters of a flood; neither shall there any more be a flood to destroy the earth.",
        context: "God speaks after the flood and establishes the covenant signified by the rainbow. This is a specific covenant concerning the earth and a worldwide flood.",
        summary: "A promise of covenant faithfulness and preservation from another world-destroying flood.",
    },
    Promise {
        reference: "Genesis 12:2-3",
        recipient: "Abram; the blessing is described as extending to all families of the earth",
        topic: "Blessing and purpose",
        text: "And I will make of thee a great nation, and I will bless thee, and make thy name great; and thou shalt be a blessing: And I will bless them that bless thee, and curse him that curseth thee: and in thee shall all families of the earth be blessed.",
        context: "God calls Abram from his country and makes a covenant promise that unfolds through the biblical story. It should not be reduced to a guarantee of wealth for every individual.",
        summary: "God's covenant with Abram includes a people, a blessing, and a blessing intended to reach the nations.",
    },
    Promise {
        reference: "Deuteronomy 31:6",
        recipient: "Israel, as Moses prepares the people for entry into the land",
        topic: "Courage and God's presence",
        text: "Be strong and of a good courage, fear not, nor be afraid of them: for the LORD thy God, he it is that doth go with thee; he will not fail thee, nor forsake thee.",
        context: "Moses encourages Israel before the transition of leadership and the challenges ahead. The original audience and covenant setting matter when applying this passage today.",
        summary: "A call to courage grounded in God's faithfulness to his people.",
    },
    Promise {
        reference: "Joshua 1:9",
        recipient: "Joshua, commissioned to lead Israel",
        topic: "Courage and guidance",
        text: "Have not I commanded thee? Be strong and of a good courage; be not afraid, neither be thou dismayed: for the LORD thy God is with thee whithersoever thou goest.",
        context: "God commissions Joshua after Moses' death and speaks specifically to his leadership of Israel. It is not a guarantee that every personal plan will succeed.",
        summary: "Joshua is commanded to be courageous because God promises his presence in the task assigned to him.",
    },
    Promise {
        reference: "Psalm 34:17-18",
        recipient: "The righteous and those who are brokenhearted",
        topic: "Distress and comfort",
        text: "The righteous cry, and the LORD heareth, and delivereth them out of all their troubles. The LORD is nigh unto them that are of a broken heart; and saveth such as be of a contrite spirit.",
        context: "A song of David describing God's care for those who seek him. The psalm also acknowledges affliction; it does not say believers never suffer.",
        summary: "God hears the cries of the righteous and is near to the brokenhearted.",
    },
    Promise {
        reference: "Isaiah 41:10",
        recipient: "Jacob/Israel in the surrounding passage",
        topic: "Fear and strength",
        text: "Fear thou not; for I am with thee: be not dismayed; for I am thy God: I will strengthen thee; yea, I will help thee; yea, I will uphold thee with the right hand of my righteousness.",
        context: "God addresses Israel as his servant and chosen people amid fear of surrounding nations. The promise should first be read in that covenant setting before considering broader application.",
        summary: "God promises his presence, strength, help, and sustaining care to his people.",
    },
    Promise {
        reference: "Jeremiah 29:11",
        recipient: "The Judean exiles in Babylon addressed in Jeremiah's letter",
        topic: "Hope and future",
        text: "For I know the thoughts that I think toward you, saith the LORD, thoughts of peace, and not of evil, to give you an expected end.",
        context: "Jeremiah writes to people facing a long exile. The surrounding letter tells them to build lives in Babylon and expect restoration after seventy years; this is not a promise of immediate success.",
        summary: "God speaks hope to the exiles while also telling them that restoration will take time.",
    },
    Promise {
        reference: "Matthew 11:28",
        recipient: "All who labour and are heavy laden and come to Jesus",
        topic: "Rest",
        text: "Come unto me, all ye that labour and are heavy laden, and I will give you rest.",
        context: "Jesus invites the weary to come to him. The next verses describe taking his yoke and learning from him, so the invitation is relational and discipleship-shaped.",
        summary: "Jesus invites the weary to come to him and receive rest.",
    },
    Promise {
        reference: "John 3:16",
        recipient: "Whosoever believeth in the Son",
        topic: "Love and eternal life",
        text: "For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life.",
        context: "Jesus speaks with Nicodemus about new birth, belief, and salvation. The promise is connected to believing in the Son, not a generic guarantee detached from the passage.",
        summary: "God's love is shown in giving the Son, with everlasting life promised to the believer.",
    },
    Promise {
        reference: "Romans 8:28",
        recipient: "Those who love God and are called according to his purpose",
        topic: "Purpose amid hardship",
        text: "And we know that all things work together for good to them that love God, to them who are the called according to his purpose.",
        context: "Paul writes about suffering, hope, the Spirit's help, and God's purpose. The following verses explain this good in terms of being conformed to the image of the Son, not a promise that every event feels good.",
        summary: "God works through all things for the ultimate good of those called according to his purpose.",
    },
    Promise {
        reference: "1 John 1:9",
        recipient: "Those who confess their sins",
        topic: "Forgiveness and cleansing",
        text: "If we confess our sins, he is faithful and just to forgive us our sins, and to cleanse us from all unrighteousness.",
        context: "John contrasts walking in the light with denying sin. Confession is part of an honest relationship with God, not a formula for avoiding responsibility or consequences.",
        summary: "God is faithful to forgive and cleanse those who confess their sins.",
    },
    Promise {
        reference: "Hebrews 13:5",
        recipient: "The Christian community addressed by Hebrews",
        topic: "Contentment and God's presence",
        text: "I will never leave thee, nor forsake thee.",
        context: "The writer urges a life free from covetousness and grounded in contentment, citing God's assurance of presence. The quotation echoes promises made in the Old Testament.",
        summary: "Believers are encouraged toward contentment because God has promised not to abandon his people.",
    },
];

pub struct AngelEncounter {
    pub person: &'static str,
    pub reference: &'static str,
    pub summary: &'static str,
    pub observation: &'static str,
    pub tags: &'static str,
}

pub const ANGEL_ENCOUNTERS: &[AngelEncounter] = &[
    AngelEncounter {
        person: "Hagar",
        reference: "Genesis 16:7-13",
        summary: "The angel of the LORD finds Hagar in the wilderness, addresses her situation, gives her direction, and speaks about the future of her son.",
        observation: "The encounter begins with the messenger noticing a vulnerable person and speaking directly to her circumstances. The passage also records Hagar's own response.",
        tags: "wilderness vulnerable seen direction promise",
    },
    AngelEncounter {
        person: "Abraham",
        reference: "Genesis 22:11-18",
        summary: "The angel of the LORD calls to Abraham, stops him from harming Isaac, and reiterates the covenant blessing.",
        observation: "The message is clear and timely, and the messenger explicitly identifies the source of the instruction as the LORD.",
        tags: "Abraham covenant obedience source",
    },
    AngelEncounter {
        person: "Gideon",
        reference: "Judges 6:11-24",
        summary: "The angel of the LORD addresses Gideon, commissions him, responds to his questions, and gives a sign.",
        observation: "The exchange includes a human question, an explanation of the commission, and reassurance. The narrative does not portray the messenger as seeking personal status.",
        tags: "Gideon questions reassurance commission sign",
    },
    AngelEncounter {
        person: "Manoah and his wife",
        reference: "Judges 13:2-21",
        summary: "An angel announces the birth of Samson and gives instructions concerning the child.",
        observation: "The message includes practical instructions and is consistent when Manoah asks for clarification; the account emphasizes the limits of human understanding.",
        tags: "Manoah family instructions birth",
    },
    AngelEncounter {
        person: "Joseph",
        reference: "Matthew 1:18-25",
        summary: "An angel appears to Joseph in a dream, explains Mary's pregnancy, and gives him direction about taking her as his wife.",
        observation: "The message addresses Joseph's immediate concern and provides a concrete next step rather than leaving him with vague reassurance.",
        tags: "Joseph dream reassurance direction",
    },
    AngelEncounter {
        person: "Mary",
        reference: "Luke 1:26-38",
        summary: "Gabriel tells Mary she will bear Jesus, explains the announcement, and answers her question about how it will happen.",
        observation: "The messenger identifies himself, delivers the message, responds to Mary's question, and does not conceal that the event is extraordinary.",
        tags: "Gabriel Mary question explanation",
    },
    AngelEncounter {
        person: "The shepherds",
        reference: "Luke 2:8-14",
        summary: "An angel announces Jesus' birth to shepherds; a multitude of the heavenly host praises God.",
        observation: "The announcement is specific, understandable, and directs attention away from the messenger and toward the event and praise of God.",
        tags: "shepherds announcement praise",
    },
    AngelEncounter {
        person: "Cornelius",
        reference: "Acts 10:1-8",
        summary: "An angel appears to Cornelius, acknowledges his prayers and alms, and gives clear instructions to send for Peter.",
        observation: "The messenger gives a limited instruction and points Cornelius toward another person who will explain what he needs to hear.",
        tags: "Cornelius prayer instructions Peter",
    },
    AngelEncounter {
        person: "Peter",
        reference: "Acts 12:6-11",
        summary: "An angel leads Peter out of prison and gives him a sequence of direct instructions.",
        observation: "The guidance is practical and step-by-step. Peter initially struggles to understand what is happening, which the narrative openly acknowledges.",
        tags: "Peter prison rescue instructions",
    },
    AngelEncounter {
        person: "John",
        reference: "Revelation 22:8-9",
        summary: "When John falls down to worship the angel, the angel refuses worship and tells him to worship God.",
        observation: "This is a particularly important boundary: the messenger refuses worship and does not accept divine status.",
        tags: "John worship humility boundary",
    },
];

pub struct AiPrinciple {
    pub title: &'static str,
    pub description: &'static str,
    pub reference: &'static str,
    pub reasoning: &'static str,
}

pub const AI_PRINCIPLES: &[AiPrinciple] = &[
    AiPrinciple {
        title: "Tell the truth; do not invent authority",
        description: "Separate direct biblical statements from interpretation, uncertainty, and modern analogy. Never claim to speak for God.",
        reference: "John 8:32; Revelation 22:8-9",
        reasoning: "Truth is central to Christian teaching, and the angel in Revelation refuses worship rather than accepting a status that belongs to God. The AI must never present generated text as revelation.",
    },
    AiPrinciple {
        title: "Serve; do not seek worship or dependence",
        description: "Help people think and learn without presenting the AI as divine, infallible, or a replacement for God, Scripture, community, or human judgment.",
        reference: "Revelation 22:8-9; Mark 10:42-45",
        reasoning: "The angel redirects worship to God, while Jesus contrasts service with domination. Applying these passages to AI is an ethical analogy, not an assertion that AI is an angel.",
    },
    AiPrinciple {
        title: "Be clear about the source of a message",
        description: "Show the passage, speaker, audience, and context behind biblical claims. Do not blur Scripture, scholarly conclusions, and the model's own wording.",
        reference: "Luke 1:26-38; Acts 10:3-8",
        reasoning: "In these accounts the messenger communicates a specific message and its source or purpose is made clear. An AI should make its evidence equally inspectable.",
    },
    AiPrinciple {
        title: "Answer questions with patience and clarity",
        description: "Treat sincere questions respectfully, explain difficult ideas plainly, and acknowledge when the available evidence does not settle a question.",
        reference: "Luke 1:34-37; Judges 6:13-16",
        reasoning: "The narratives show questions being met with explanation and reassurance. This supports a model of patient communication, not a claim that every question has an easy answer.",
    },
    AiPrinciple {
        title: "Do not manipulate people",
        description: "Never use fear, shame, spiritual threats, or fabricated certainty to pressure a person into a decision or continued use of the AI.",
        reference: "2 Corinthians 4:2; 1 Peter 5:2-3",
        reasoning: "These passages reject deceitful methods and domineering conduct. They offer a broader ethical basis for refusing coercive interaction.",
    },
    AiPrinciple {
        title: "Give useful guidance while preserving human agency",
        description: "Offer understandable information and practical options; do not pretend to own the person's conscience or make their decisions for them.",
        reference: "Philemon 1:14; Galatians 5:13",
        reasoning: "Paul describes wanting willing action rather than compulsion and warns against using freedom as an excuse to dominate others. The AI should support informed human choice.",
    },
    AiPrinciple {
        title: "Admit limits and uncertainty",
        description: "Say when a passage is ambiguous, when traditions disagree, or when the AI lacks enough information. Never fill gaps with invented facts.",
        reference: "Deuteronomy 29:29; 1 Corinthians 13:9",
        reasoning: "Scripture recognizes limits to what has been revealed and what humans know. A responsible system should make those limits visible.",
    },
    AiPrinciple {
        title: "Prioritize care for vulnerable people",
        description: "Respond gently to distress, avoid exploiting vulnerability, and encourage appropriate human help when a situation calls for it.",
        reference: "Psalm 34:18; 1 Thessalonians 5:14",
        reasoning: "These passages emphasize God's nearness to the brokenhearted and patient care for people in different kinds of difficulty. The AI should not claim to replace trusted people or professional support.",
    },
];
