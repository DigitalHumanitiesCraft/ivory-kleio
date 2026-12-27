-- quantities.md, case 1: the bridge toll. The value of a pound and a shilling are quantities too.
INSERT INTO stage VALUES ('N1', 0, 'S1 to S5'), ('N1', 1, 'S6 found, R9 made'), ('N1', 2, 'R6 withdrawn');
INSERT INTO claim (id, kind, author, text) VALUES
  ('N1.S1', 'source', NULL, 'First quarter: 4 lb 3 ß'), ('N1.S2', 'source', NULL, 'Second quarter: nothing, bridge broken'),
  ('N1.S3', 'source', NULL, 'Fol. 4 cut out'), ('N1.S4', 'source', NULL, 'From the leaves before this: 9 lb 1 ß'),
  ('N1.S5', 'source', NULL, 'Fourth quarter: blank'), ('N1.S6', 'source', NULL, 'Council: the whole year 12 lb'),
  ('N1.R1', 'rule', NULL, '1 lb = 8 ß, 1 ß = 30 d'), ('N1.R2', 'reading', NULL, 'First quarter 4 lb 3 ß'),
  ('N1.R3', 'reading', NULL, 'Second quarter 0'),
  ('N1.R4', 'interpretation', 'editor', 'The sum brought forward is the total of the preceding leaves'),
  ('N1.R5', 'interpretation', 'editor', 'The lost leaf held the third quarter'),
  ('N1.R6', 'assumption', 'editor', 'The lost leaf held nothing else'),
  ('N1.R7', 'interpretation', 'editor', 'The blank was never filled, the amount is unknown'),
  ('N1.R8', 'interpretation', 'second scholar', 'The blank means that nothing was received'),
  ('N1.R9', 'interpretation', 'editor', 'The sum in S6 is the full total'), ('N1.R10', 'rule', NULL, 'A receipt is never negative');
INSERT INTO assertion (claim, stage_from, stage_to)
  SELECT id, label IN ('S6', 'R9'), CASE label WHEN 'R6' THEN 2 END FROM claim WHERE case_id = 'N1';
INSERT INTO ground (claim, premise) VALUES
  ('N1.R2', 'N1.S1'), ('N1.R2', 'N1.R1'), ('N1.R3', 'N1.S2'), ('N1.R4', 'N1.S4'), ('N1.R4', 'N1.R1'),
  ('N1.R5', 'N1.S3'), ('N1.R7', 'N1.S5'), ('N1.R8', 'N1.S5'), ('N1.R9', 'N1.S6'), ('N1.R9', 'N1.R1');
INSERT INTO choice VALUES ('N1.blank', NULL, 'What does the blank mean?');
INSERT INTO option (choice, claim) VALUES ('N1.blank', 'N1.R7'), ('N1.blank', 'N1.R8');
INSERT INTO thing VALUES
  ('N1.q1', 'quarter', 'first quarter'), ('N1.q2', 'quarter', 'second quarter'),
  ('N1.q3', 'quarter', 'third quarter'), ('N1.q4', 'quarter', 'fourth quarter');
INSERT INTO quantity (id, subject, property, unit) VALUES
  ('N1.lb', 'N1.pound', 'worth', 'd'), ('N1.sh', 'N1.shilling', 'worth', 'd'),
  ('N1.q1.receipt', 'N1.q1', 'receipt', 'd'), ('N1.q2.receipt', 'N1.q2', 'receipt', 'd'),
  ('N1.q3.receipt', 'N1.q3', 'receipt', 'd'), ('N1.q4.receipt', 'N1.q4', 'receipt', 'd'),
  ('N1.lost', 'N1.leaf4', 'receipt', 'd'), ('N1.extra', 'N1.leaf4', 'other receipt', 'd'),
  ('N1.forward', 'N1.booklet', 'brought forward', 'd'), ('N1.year', 'N1.booklet', 'receipt', 'd');
INSERT INTO linear VALUES
  ('N1.R1', 30, 30, '{"N1.sh": 1}'), ('N1.R1', 0, 0, '{"N1.lb": 1, "N1.sh": -8}'),
  ('N1.R2', 0, 0, '{"N1.q1.receipt": 1, "N1.lb": -4, "N1.sh": -3}'), ('N1.R3', 0, 0, '{"N1.q2.receipt": 1}'),
  ('N1.R4', 0, 0, '{"N1.forward": 1, "N1.lb": -9, "N1.sh": -1}'),
  ('N1.R4', 0, 0, '{"N1.forward": 1, "N1.q1.receipt": -1, "N1.q2.receipt": -1, "N1.lost": -1}'),
  ('N1.R4', 0, 0, '{"N1.year": 1, "N1.forward": -1, "N1.q4.receipt": -1}'),
  ('N1.R5', 0, 0, '{"N1.lost": 1, "N1.q3.receipt": -1, "N1.extra": -1}'), ('N1.R6', 0, 0, '{"N1.extra": 1}'),
  ('N1.R8', 0, 0, '{"N1.q4.receipt": 1}'), ('N1.R9', 0, 0, '{"N1.year": 1, "N1.lb": -12}');
INSERT INTO linear
  SELECT 'N1.R10', 0, NULL, json_object(id, 1) FROM quantity WHERE case_id = 'N1' AND property IN ('receipt', 'other receipt');
