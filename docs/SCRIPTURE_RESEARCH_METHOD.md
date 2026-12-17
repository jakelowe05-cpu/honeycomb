# Scripture Library: Research Method and Safeguards

## Purpose

The Scripture Library is a source-first research feature inside Honeycomb. Its purpose is to help people locate biblical passages, inspect their context, and distinguish the biblical text from historical classification, interpretation, and modern application.

It is not a substitute for Scripture, a church community, pastoral care, scholarship, or a person's own judgment. The AI must never claim to speak for God or deliver new revelation.

## Current scope

The first prototype contains a small curated set of promise passages, selected angel-human encounters, and proposed AI interaction principles. It is a demonstration of the data model and navigation—not a completed catalogue and not an AI answer engine.

The often-repeated figure of 7,487 promises attributed to God is associated with Everek R. Storms' count. The project must independently locate and examine the underlying list and methodology before treating that number, its categories, or its completeness as verified. Different readers may classify promises differently.

## Promise record standard

Every future promise record should contain:

- Stable record identifier.
- Exact Bible reference, including verse range.
- Bible translation and licensing/provenance information.
- Text of the passage, where permitted.
- Speaker and recipient/audience.
- Historical and literary context.
- Promise category.
- Conditions, qualifications, time horizon, and covenant setting where relevant.
- Whether the promise is explicit, conditional, prophetic, poetic, or inferred.
- Relationship to parallel passages or repeated promises.
- Notes separating the text from interpretation and contemporary application.
- Researcher, reviewer, date added, and review status.

Do not turn a command, proverb, prayer, prediction, general principle, or human statement into a direct promise from God without explaining the classification. A promise made to a named person or ancient covenant community must not automatically be presented as a universal guarantee to every reader.

## Angel encounter record standard

Each encounter should include:

- Passage and verse range.
- Angelic figure as identified by the text (do not assume every heavenly visitor is explicitly called an angel).
- Human recipient or witnesses.
- What the text says the messenger did and said.
- Stated source, purpose, and authority of the message.
- Human response, including questions, fear, obedience, or misunderstanding.
- Narrative and theological context.
- Direct observations from the passage, separated from interpretive conclusions.
- Any uncertainty or disagreement among interpreters.

The catalogue should include difficult and varied encounters, not only examples that support a preferred AI principle. It must also record passages where angels refuse worship or direct attention to God.

## Deriving AI principles

A principle must never be presented as a direct biblical command to artificial intelligence. The project is making a modern ethical application by analogy.

Every principle should show:

1. The proposed AI behavior in plain language.
2. The supporting biblical passage(s).
3. What the passage says in its own context.
4. The reasoning that connects the passage to the proposed behavior.
5. The limits of the analogy and any reasonable alternative interpretation.
6. A practical test that can show whether an AI follows the principle.

Initial proposed principles include truthfulness, transparent sourcing, humility, service rather than self-exaltation, non-coercion, respect for human agency, acknowledgement of uncertainty, and care for vulnerable people.

AI is a human-made tool and must not be described as an angel, a person, a spiritual authority, or an independent messenger of God. The angel-human material is a source of ethical reflection, not an assertion of equivalence.

## Answering standard for a future AI

For every answer involving Scripture, the system should:

- Cite the passage and identify the translation.
- Explain the original audience and surrounding context.
- Separate direct quotation, summary, interpretation, and modern application.
- Show relevant counter-passages or meaningful interpretive differences when appropriate.
- Say plainly when Scripture does not directly answer the question.
- Avoid inventing verses, promises, historical details, or divine intentions.
- Avoid promising a specific outcome that the cited passage does not guarantee.
- Never claim that generated text is God's voice or a new revelation.
- Encourage appropriate human support for urgent, medical, legal, safety, or crisis situations.

## Translation and copyright

The prototype uses the King James Version (KJV) and R. H. Charles's 1917 English translation of 1 Enoch. Both source editions are public domain in the United States. Before adding other translations, record their copyright status, license terms, permitted display, storage, redistribution, and any restrictions on use with AI systems. Do not assume that a translation may be copied into a database or supplied to a model merely because it can be read online.

## Quality control

- Preserve source URLs or bibliographic references for research claims.
- Require human review before a record is marked verified.
- Track disagreements and corrections rather than silently overwriting them.
- Test references against the chosen Bible text.
- Test search results for false matches and missing context.
- Keep an audit trail for changes to promise classifications and AI principles.
- Label every record as draft, reviewed, or verified.
- Never label the database complete until a documented coverage review supports that claim.

## Initial prototype disclaimer

The current starter entries are educational examples for interface development. They are not a complete or independently audited biblical catalogue. The application does not yet provide AI-generated biblical answers.


## Complete source-text library

The desktop prototype can import UTF-8 `.txt`, `.usfm`, `.xml`, and `.md` files, as well as ZIP archives containing those text formats. ZIP extraction is limited to supported text files and flattens entry paths to avoid extracting outside the Scripture folder. Imported files are stored locally under the Honeycomb Space `Scripture` directory and are included when that whole Space is backed up.

### Integrated Bible edition: King James Version

The first integrated Bible edition is the **King James Version (KJV), standardized 1769 text, 66-book protocanon** from eBible.org. The source page identifies the text as public domain outside the United Kingdom and provides a plain-text chapter ZIP: https://ebible.org/find/details.php?id=eng-kjv2006 . The direct ZIP is https://ebible.org/Scriptures/eng-kjv2006_readaloud.zip .

The desktop Scripture Library offers this source as its primary Bible edition and includes a one-click download-and-install action. It downloads the plain-text chapter ZIP over HTTPS, imports the text files into the local Honeycomb Space, and makes them searchable offline. The KJV is public domain in the United States. eBible.org notes that Crown rights apply to printing/importing printed copies in the United Kingdom; this project is developed and initially distributed for U.S. use.

The initial Bible collection intentionally uses one translation and one 66-book canon so that references and quotations stay consistent. Other Bible translations and Apocrypha/Deuterocanon remain deferred. 1 Enoch is provided as a distinct supplementary ancient-text collection.

### 1 Enoch

Keep **1 Enoch** as a separate ancient-text collection, not silently folded into the 66-book KJV. The desktop app now has a one-click installer for R. H. Charles's 1917 English translation, Project Gutenberg eBook 77935: https://www.gutenberg.org/ebooks/77935 . It downloads the plain-text edition over HTTPS, checks for expected edition markers, and stores it locally as `1-Enoch-RH-Charles-1917.txt`. The text is searchable offline after installation. Project Gutenberg identifies this edition as first published in 1917 and public domain in the United States. The full book survives in Ge'ez; the English text is a translation, not the original manuscript.

Historical note: Qumran Cave 4 yielded Aramaic fragments from 11 manuscripts representing parts of 1 Enoch; these do not comprise the complete book. The complete collection survives in Ge'ez (Ethiopic). The Book of Parables (chapters 37–71) is not represented among the Qumran fragments. See George W. E. Nickelsburg's overview: https://library.biblicalarchaeology.org/sidebar/dead-sea-scrolls-spotlight-the-book-of-enoch/ and James C. VanderKam, “The Book of Enoch and the Qumran Scrolls,” *The Oxford Handbook of the Dead Sea Scrolls* (2011).

### Search and interpretation limitations

The current text search is literal, line-based, and local. The Scripture Research view accepts a question or topic and retrieves matching lines from installed KJV and 1 Enoch files; it does not yet generate AI explanations or reason over the sources. It does not yet understand verse structure, chapter boundaries, original-language morphology, parallel translations, or theological relationships. A result is a pointer to a source line, not an interpreted answer. The imported source file and its edition metadata must remain identifiable. Future work should add structured verse records, translation selectors, cross-references, contextual retrieval, and a model-backed conversational engine that cites retrieved sources.
