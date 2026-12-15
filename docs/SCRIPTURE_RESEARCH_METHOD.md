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

The prototype uses King James Version quotations, which are public domain in the United States. Before adding other translations, record their copyright status, license terms, permitted display, storage, redistribution, and any restrictions on use with AI systems. Do not assume that a translation may be copied into a database or supplied to a model merely because it can be read online.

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

### Recommended first Bible source

eBible.org provides several public-domain source editions with downloadable plain-text chapter ZIPs:

- **King James Version (1769, 66-book protocanon):** https://ebible.org/find/details.php?id=eng-kjv2006
- **King James Version with Apocrypha/Deuterocanon:** https://www.ebible.org/find/details.php?id=eng-kjv
- **World English Bible (66-book edition):** https://www.ebible.org/find/details.php?id=engwebp

The KJV text is public domain in the United States; eBible notes the special Crown rights applicable to printing the KJV in the United Kingdom. The WEB is public domain, but its name is a trademark and its text should not be altered while continuing to label it WEB. Download the plain-text chapter ZIP for the desired edition and import it through Scripture Library → Complete texts.

The library keeps editions as separate files rather than merging their wording or silently choosing one canon. The KJV with Apocrypha is a wider collection than the 66-book editions, but it still does not include 1 Enoch. The Ethiopian Orthodox tradition includes 1 Enoch as canonical; other Jewish and Christian traditions classify it differently.

### 1 Enoch

Keep **1 Enoch** as a separate ancient-text collection, not silently folded into the 66-book Bible. A public-domain-in-the-US English source is R. H. Charles's 1917 translation, available as Project Gutenberg eBook 77935: https://www.gutenberg.org/ebooks/77935 . Download its plain-text format and import the `.txt` file.

Historical note: Qumran Cave 4 yielded Aramaic fragments from 11 manuscripts representing parts of 1 Enoch; these do not comprise the complete book. The complete collection survives in Ge'ez (Ethiopic). The Book of Parables (chapters 37–71) is not represented among the Qumran fragments. See George W. E. Nickelsburg's overview: https://library.biblicalarchaeology.org/sidebar/dead-sea-scrolls-spotlight-the-book-of-enoch/ and James C. VanderKam, “The Book of Enoch and the Qumran Scrolls,” *The Oxford Handbook of the Dead Sea Scrolls* (2011).

### Search and interpretation limitations

The current text search is literal, line-based, and local. It does not yet understand verse structure, chapter boundaries, original-language morphology, parallel translations, or theological relationships. A result is a pointer to a source line, not an interpreted answer. The imported source file and its edition metadata must remain identifiable. Future work should add structured verse records, translation selectors, cross-references, and retrieval that always returns surrounding context.
