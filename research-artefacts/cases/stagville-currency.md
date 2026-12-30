# Stagville currency contract

Historical case `CASE-STAG-001`, draft of 2026-12-27, awaiting the project owner's review. It turns one page of the [Stagville case](https://github.com/chpollin/hist-info-model/blob/main/knowledge/03-examples/Stagville-Case.md) into entries, questions and expected answers. The operations were defined before the general prototype existed. It relates to the requirement candidates H01 and H03 to H07 in the [specification](../../knowledge/specification.md).

## Source and state of checking

The page is number 75 of *Blotter Commencing August 1808*, 00133_sv0061, Stagville Accounts, [FromThePage, page 7956](https://fromthepage.com/display/display_page?page_id=7956), headed "Stagville December 28th 1808". An LLM agent compared the entries below with the page image on 2026-12-27. No person has verified them. The licence of images and transcription is unsettled, so this file quotes single entries only.

The image changes two points of the published transcription. The transcribers give the mark after two of the amounts as "VGF?" and "VCY?". The agent reads "VCy" in both places, with a raised or trailing y, and "V.C." in a third. The three amounts below the first carry a double mark in the position of "VCy", which the transcription renders as an apostrophe.

## Entries

Amounts are pounds, shillings and pence. S1 to S4 form one entry, "Merchandise To Sundries Dr", with one recorded total.

| ID | Wording in short | Amount in the description | Mark | Account columns |
|---|---|---|---|---|
| S1 | Wm & Henry Haxall for Sundries, $225.81 | 67.14.10 1/2 | VCy | 112.18.1 |
| S2 | William Inglis for Ditto | 61.0.6 | double mark | 101.14.2 |
| S3 | James & M Dunlop for Do | 59.9.2 | double mark | 99.2.0 |
| S4 | Robert Caldwell for Do | 4.10.0 | double mark | 7.10.0 |
| | Recorded total of S1 to S4 | | | 321.4.3 |
| S5 | James & John Dunlop, 9 hogsheads tobacco, 11,354 lb at 21/ | 119.4.4 | VCy | 198.4.0 |
| S6 | James & John Dunlop, balance due by settlement | 48.2.9 | V.C. | none |

## Readings

A reading is a statement by a named person or agent about what the source means. Every reading here was proposed by the agent on 2026-12-27 and none is adopted.

| ID | Reading | Evidence on the page |
|---|---|---|
| R1 | "VCy" and "V.C." mark a pound of account with six shillings to the dollar | S1 gives $225.81 beside 67.14.10 1/2 |
| R2 | The account columns count ten shillings to the dollar | S1 gives $225.81 beside 112.18.1 |
| R3 | The double marks in S2 to S4 repeat "VCy" | Each amount stands to its column amount as six to ten, within a penny |
| R4a | The column amount of S5 is 198.4.0 as written | The image shows a single 4 in the shilling column |
| R4b | The column amount of S5 is a slip for 198.14.0 | 11,354 lb at 21 shillings per 100 lb gives 119.4.4, which converts to 198.13.11 |

R4a and R4b exclude each other. R1 and R2 use ratios found in the entry. That "VCy" stands for Virginia currency and the columns for North Carolina currency is a further inference, on which no figure below depends. No period source for ten shillings in North Carolina has been verified.

The description and the column of an entry record one sum of money in two units. The contract states this as a relation between the two amounts, because Q2 depends on it.

## Questions and expected answers

Calculation is exact. Dollar results are shown to the cent, except where a half cent matters.

### Q1 What did the four purchases S1 to S4 cost in dollars?

| Derivation | Sum | Dollars | Rests on |
|---|---|---|---|
| Account columns | 321.4.3, equal to the recorded total | 642.425 | R2 |
| Descriptions | 192.14.6 1/2 | 642.42 | R1, R3 |

The answer names both derivations, their agreement to within a cent, the entries used and the readings each rests on.

### Q2 What do all pound amounts in S1 to S4 add up to?

The operation is refused with two reasons. The amounts are in two units, and each entry records the same money twice. A plain addition gives 513.18.9 1/2, which means nothing. Converting first and then adding gives $1,284.85, which is twice the cost. A solution that only checks units passes the first trap and fails the second.

### Q3 How much is the balance S6?

The answer is $160.46 under R1, or 80.4.7 in the unit of the columns under R1 and R2. The proposed reading leaves the columns empty. Mark the equivalent as derived. Recording it as a figure read on the page would misrepresent that reading.

### Q4 What did the tobacco S5 bring in dollars?

| Basis | Dollars | Rests on |
|---|---|---|
| Description | 397.39 | R1 |
| Columns as written | 396.40 | R2, R4a |
| Columns corrected | 397.40 | R2, R4b |

The answer keeps all three and reports that the description and the columns as written disagree by about a dollar. It does not select one. A researcher can adopt R4b, and the answer then records who did so and why.

### Q5 What changes when a reading changes?

In the first variant the researcher withdraws R3. The description route of Q1 becomes incomplete. It gives $225.81 for S1 and lists S2 to S4 as amounts without an established unit. The column route of Q1 and the answers to Q3 and Q4 stay as they are.

In the second variant the researcher replaces six by eight shillings in R1. Hold R3 fixed to isolate the effect of this change. The observed ratio of six to ten remains the same, but the new rate no longer explains it. Whether the repeated marks still warrant R3 requires a separate judgement.

| Result | Before | After |
|---|---|---|
| Q1, description route | 642.42 | 481.82 |
| Q3, dollars | 160.46 | 120.34 |
| Q4, description | 397.39 | 298.04 |

The column amount in Q3 changes as well. The column routes of Q1 and Q4 do not. The answer also reports a contradiction with the source, since S1 would then be worth $169.36 where the page says $225.81. The contradiction is shown and the decision remains with the researcher. In both variants the earlier answers can still be retrieved with the readings they rested on.

## Required behaviour

1. An amount is stored with its wording, its place in the source and its unit. A unit may be unestablished, and the amount then takes part in no sum.
2. Every answer lists the entries and readings it rests on.
3. Amounts in different units are never added without a named conversion, and one sum of money recorded twice is counted once.
4. Readings that exclude each other lead to separate answers and are never combined.
5. Withdrawing or changing a reading identifies the affected answers and leaves the others unchanged.
6. A refusal, an incomplete answer and an answer of zero can be told apart.

## Executable case

The [case file](../../cases/basic-money.ivory) uses this draft's proposed readings. It names no expected sets of grounds in the answers. The [separate revision test](../../tests/stagville.rs) specifies grounds and exact values for the principal findings. It uses the two edits in the case file independently on copies of the initial reading. It also exposes the written dollar figure in S1 as a reading of the existing trace. Historical review remains open.

| Question | What the case checks | What remains open |
|---|---|---|
| Q1 | Separate totals and grounds for descriptions and columns | Check the entries and the written total on the page. |
| Q2 | Ordinary sums report gaps. With [one amount per purchase](../../knowledge/notation.md#one-amount-per-reference), the raw sum refuses incompatible units and identifies four repeated purchases. Conversion leaves all four pairs. Without `Pairings` the converted sum reports eight unresolved links. The [test](../../tests/reference_sums.rs) checks the grounds and claim positions. | Check each pairing against the image and assess whether the four purchases are distinct. |
| Q3 | A calculated equivalent is available. The query for a recorded column amount returns `nothing`. | Only inspection of the image can establish whether the column is blank. |
| Q4 | Compare the description with each of the two proposed column readings. | Assess the written digit and the proposed correction separately. |
| Q5 | The case uses a temporary exclusion at the original rate. The revision test records the withdrawal at that rate and changes the rate in a separate run. It compares the answers, the affected questions and the difference between the calculated and written S1 amounts. | Judge the subtotal, the discrepancy and the grounds for retaining R3 under another rate. The numerical difference leaves the interpretation open. |

The [M6 review](../../knowledge/plan.md#proposed-review-of-the-stagville-page) calls for comparisons across revisions. [M4](../../knowledge/plan.md#m4-changes) concerns the automatic identification of affected answers.

## Comparison with existing systems

The same entries, readings and questions are to be built in PostgreSQL, once with plain tables and once with ProvSQL. The comparison asks what a user has to write by hand for Q2 and Q5, and whether a query written without attention to the readings can return a wrong sum unnoticed. If the existing systems meet all six points with moderate effort, the case gives no argument for a new kernel. The owner has since decided for a native engine because of the aim of the research, and the comparison then shows what it adds.

## Limits

One page of one ledger cannot show that the behaviour generalises. Vague dates, probabilities, several users and storage on disk are outside this case. The [check script](check_stagville_currency.py) recomputes the figures and does not implement the operations.

## Open for the owner's review

- Whether the reading "VCy" and the double marks as repetition are accepted as the starting point.
- Whether an incomplete answer, as in the first variant of Q5, is useful or should be refused.
- Whether these are questions a historian would ask of this ledger, and which one is missing.
