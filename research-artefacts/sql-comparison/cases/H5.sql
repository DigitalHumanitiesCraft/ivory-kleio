-- theory.md, case 5: Korn that crosses from one book into another.
INSERT INTO stage VALUES ('H5', 0, 'before S7'), ('H5', 1, 'S7 found, R5 withdrawn');
INSERT INTO predicate (id, functional) VALUES ('stands on', 0), ('records', 0);
INSERT INTO claim (id, kind, author, text) VALUES
  ('H5.S1', 'source', NULL, 'Rent book: in this book Korn means rye'), ('H5.S2', 'source', NULL, 'Miller: what I call Korn is spelt'),
  ('H5.S3', 'source', NULL, 'Rent book fol. 8: from Obernau 5 Malter Korn'), ('H5.S4', 'source', NULL, 'Miller fol. 3: to St Aegidien 3 Malter Korn'),
  ('H5.S5', 'source', NULL, 'Rent book fol. 9: copied from the miller, 3 Malter Korn'),
  ('H5.S6', 'source', NULL, 'Abbot: send me 2 Malter Korn'), ('H5.S7', 'source', NULL, 'Slip: leaves 8 and 9, rye 5, spelt 3'),
  ('H5.W1', 'rule', NULL, 'Both books use the same Malter'), ('H5.W2', 'rule', NULL, 'Folios 8 and 9 contain only S3 and S5'),
  ('H5.R1', 'interpretation', 'Tollmar', 'S3 means rye'), ('H5.R2', 'interpretation', 'Tollmar', 'S4 means spelt'),
  ('H5.R3', 'interpretation', 'Tollmar', 'S5 records the same delivery as S4'),
  ('H5.R4', 'interpretation', 'Tollmar', 'S5 means spelt, the miller''s word'),
  ('H5.R5', 'interpretation', 'Eckloh', 'S5 means rye, the rule of the book'), ('H5.R6', 'interpretation', 'Tollmar', 'S5 means spelt'),
  ('H5.amounts', 'reading', NULL, 'The amounts of S3, S4 and S5 in one Malter');
INSERT INTO assertion (claim, stage_from, stage_to)
  SELECT id, label IN ('S7', 'R6'), CASE label WHEN 'R5' THEN 1 END FROM claim WHERE case_id = 'H5';
INSERT INTO ground (claim, premise) VALUES
  ('H5.R1', 'H5.S3'), ('H5.R1', 'H5.S1'), ('H5.R2', 'H5.S4'), ('H5.R2', 'H5.S2'), ('H5.R3', 'H5.S5'),
  ('H5.R4', 'H5.S5'), ('H5.R4', 'H5.R3'), ('H5.R4', 'H5.S2'), ('H5.R5', 'H5.S5'), ('H5.R5', 'H5.S1'), ('H5.R6', 'H5.S7'),
  ('H5.amounts', 'H5.S3'), ('H5.amounts', 'H5.S4'), ('H5.amounts', 'H5.S5'), ('H5.amounts', 'H5.W1');
INSERT INTO choice VALUES ('H5.korn', NULL, 'What does Korn mean in S5?');
INSERT INTO option (choice, claim) VALUES ('H5.korn', 'H5.R4'), ('H5.korn', 'H5.R5');
INSERT INTO predicate (id, functional) VALUES ('means grain', 1);
INSERT INTO thing VALUES
  ('H5.rye', 'grain', 'rye'), ('H5.spelt', 'grain', 'spelt'), ('H5.leaves', 'leaves', 'folios 8 and 9 of the rent book'),
  ('H5.entry3', 'entry', 'S3'), ('H5.entry4', 'entry', 'S4'), ('H5.entry5', 'entry', 'S5'), ('H5.entry6', 'letter', 'S6'),
  ('H5.delivery3', 'delivery', 'delivery of S3'), ('H5.delivery4', 'delivery', 'delivery of S4'), ('H5.delivery5', 'delivery', 'delivery of S5');
INSERT INTO statement (claim, subject, predicate, object) VALUES
  ('H5.W2', 'H5.entry3', 'stands on', 'H5.leaves'), ('H5.W2', 'H5.entry5', 'stands on', 'H5.leaves'),
  ('H5.S3', 'H5.entry3', 'records', 'H5.delivery3'), ('H5.S4', 'H5.entry4', 'records', 'H5.delivery4'),
  ('H5.S5', 'H5.entry5', 'records', 'H5.delivery5'), ('H5.R3', 'H5.delivery5', 'same as', 'H5.delivery4'),
  ('H5.R1', 'H5.entry3', 'means grain', 'H5.rye'), ('H5.R2', 'H5.entry4', 'means grain', 'H5.spelt'),
  ('H5.R4', 'H5.entry5', 'means grain', 'H5.spelt'), ('H5.R5', 'H5.entry5', 'means grain', 'H5.rye'),
  ('H5.R6', 'H5.entry5', 'means grain', 'H5.spelt');
INSERT INTO closed (claim, predicate, object) VALUES ('H5.W2', 'stands on', 'H5.leaves');
INSERT INTO quantity (id, subject, property, unit) VALUES
  ('H5.entry3.malter', 'H5.entry3', 'amount', 'Malter'), ('H5.entry4.malter', 'H5.entry4', 'amount', 'Malter'),
  ('H5.entry5.malter', 'H5.entry5', 'amount', 'Malter'), ('H5.entry6.malter', 'H5.entry6', 'amount', 'Malter');
INSERT INTO linear VALUES
  ('H5.amounts', 5, 5, '{"H5.entry3.malter": 1}'), ('H5.amounts', 3, 3, '{"H5.entry4.malter": 1}'),
  ('H5.amounts', 3, 3, '{"H5.entry5.malter": 1}'), ('H5.S6', 2, 2, '{"H5.entry6.malter": 1}');
