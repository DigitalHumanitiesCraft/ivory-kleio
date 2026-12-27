-- theory.md, case 4: a date that confirms itself.
INSERT INTO stage VALUES ('H4', 0, '2006'), ('H4', 1, '2007, S4 read'), ('H4', 2, '2012, note on letter B');
INSERT INTO predicate (id, functional) VALUES ('same hand', 0), ('written about', 1);
INSERT INTO claim (id, kind, author, text) VALUES
  ('H4.S1', 'source', NULL, 'Letter A: the new tower is almost roofed'), ('H4.S2', 'source', NULL, 'Letter B'),
  ('H4.S2-back', 'source', NULL, 'Back of letter B: received 1483'), ('H4.S3', 'source', NULL, 'Account 1468: roofer for the new tower'),
  ('H4.S4', 'source', NULL, 'Chronicle: towers roofed in 1468 and 1483'),
  ('H4.W1', 'rule', NULL, 'A letter saying a tower is almost roofed was written in the year of roofing'),
  ('H4.R1', 'interpretation', 'Brandtner 1974', 'Letters A and B are by one hand'),
  ('H4.R2', 'assumption', 'Brandtner 1974', 'Wernau built only one new tower in that century'),
  ('H4.R3', 'interpretation', 'Brandtner 1974', 'A was written in 1468'),
  ('H4.R4', 'interpretation', 'Brandtner 1974', 'This hand belongs to the year 1468'),
  ('H4.R5', 'interpretation', 'Brandtner 1974', 'B was written about 1468'),
  ('H4.R6', 'interpretation', 'Brandtner 1974', 'The hand confirms 1468 for A'),
  ('H4.R7', 'interpretation', 'Onkerd 1990', 'A was written in 1468'), ('H4.R8', 'interpretation', 'catalogue 2005', 'A was written in 1468'),
  ('H4.R9', 'interpretation', 'Brandtner 2007', 'A was written in 1468 or 1483'),
  ('H4.R9-1468', 'interpretation', NULL, 'A means the tower at the upper gate'),
  ('H4.R9-1483', 'interpretation', NULL, 'A means the tower at the lower gate'),
  ('H4.R10', 'interpretation', 'Enzigk 2012', 'B was written in 1483 or earlier');
-- Only R2 is withdrawn by name. What rested on it is left asserted and has to fall by itself.
INSERT INTO assertion (claim, stage_from, stage_to)
  SELECT id, CASE WHEN label IN ('S4', 'R9', 'R9-1468', 'R9-1483') THEN 1 WHEN label IN ('S2-back', 'R10') THEN 2 ELSE 0 END,
         CASE label WHEN 'R2' THEN 1 END
  FROM claim WHERE case_id = 'H4';
INSERT INTO ground (claim, premise) VALUES
  ('H4.R1', 'H4.S1'), ('H4.R1', 'H4.S2'), ('H4.R3', 'H4.S1'), ('H4.R3', 'H4.S3'), ('H4.R3', 'H4.W1'), ('H4.R3', 'H4.R2'),
  ('H4.R4', 'H4.R3'), ('H4.R5', 'H4.R1'), ('H4.R5', 'H4.R4'), ('H4.R6', 'H4.R4'), ('H4.R7', 'H4.R3'), ('H4.R8', 'H4.R7'),
  ('H4.R9', 'H4.S1'), ('H4.R9', 'H4.S4'), ('H4.R9', 'H4.W1'), ('H4.R9-1468', 'H4.S4'), ('H4.R9-1483', 'H4.S4'),
  ('H4.R10', 'H4.S2-back');
INSERT INTO choice VALUES ('H4.tower', 'H4.R9', 'Which tower does letter A mean?');
INSERT INTO option (choice, claim) VALUES ('H4.tower', 'H4.R9-1468'), ('H4.tower', 'H4.R9-1483');
INSERT INTO thing VALUES ('H4.A', 'letter', 'A'), ('H4.B', 'letter', 'B');
INSERT INTO quantity (id, subject, property, unit, whole) VALUES
  ('H4.A.written', 'H4.A', 'written', 'year', 1), ('H4.B.written', 'H4.B', 'written', 'year', 1);
INSERT INTO linear
  SELECT id, 1468, 1468, '{"H4.A.written": 1}' FROM claim WHERE id IN ('H4.R3', 'H4.R6', 'H4.R7', 'H4.R8', 'H4.R9-1468');
INSERT INTO linear VALUES ('H4.R9-1483', 1483, 1483, '{"H4.A.written": 1}'), ('H4.R10', NULL, 1483, '{"H4.B.written": 1}');
INSERT INTO statement (claim, subject, predicate, object) VALUES
  ('H4.R1', 'H4.A', 'same hand', 'H4.B'), ('H4.R5', 'H4.B', 'written about', '1468');
