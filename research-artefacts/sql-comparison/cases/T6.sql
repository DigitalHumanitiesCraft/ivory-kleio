-- texts.md, case 6: false charter, true gift, honest confirmation.
INSERT INTO stage VALUES ('T6', 0, 'before R8'), ('T6', 1, 'R8 withdraws R1');
INSERT INTO predicate (id, functional) VALUES ('given by', 0), ('dates itself', 1), ('repeats', 0), ('genuine as', 0), ('saw', 0), ('independently attested by', 0), ('evidence for', 0);
INSERT INTO claim (id, kind, author, text) VALUES
  ('T6.S1', 'source', NULL, 'Charter of Bishop Adalwin, calls itself of 1083, abbot Reginher present'),
  ('T6.S2', 'source', NULL, 'Account book of Sankt Emmen, 1168 to 1181, one hand'),
  ('T6.S3', 'source', NULL, 'The bishop''s judge, 1310, has seen S1 and repeats its text'),
  ('T6.S4', 'source', NULL, 'Tithe roll, 1120: the mill that Bishop Adalwin gave'),
  ('T6.S5', 'source', NULL, 'Office holders: Adalwin 1079 to 1090, abbot Reginher 1095 to 1107'),
  ('T6.R1', 'interpretation', 'Stoll', 'S1 and S2 are by one hand, S1 was written 1168 to 1181'),
  ('T6.R2', 'rule', NULL, 'Who is called abbot had become abbot'),
  ('T6.R3', 'interpretation', 'Weyd', 'S1 was not written before 1095'),
  ('T6.R4', 'interpretation', 'Weyd', 'S1 existed in 1310, S3 is genuine, the judge saw S1'),
  ('T6.R5', 'rule', NULL, 'A source confirms another only if it cannot have taken the content from it'),
  ('T6.R6', 'interpretation', 'Weyd', 'The gift of the mill is attested independently of S1, 1079 to 1090'),
  ('T6.R7', 'rule', NULL, 'Falseness removes evidential value but proves nothing false'),
  ('T6.R7-applied', 'interpretation', NULL, 'S1 is no evidence for its content'),
  ('T6.S5-date', 'assumption', NULL, 'Added: a list that names a term ending in 1107 was written in 1107 or later');
INSERT INTO assertion (claim, stage_from, stage_to)
  SELECT id, 0, CASE id WHEN 'T6.R1' THEN 1 END FROM claim WHERE case_id = 'T6';
INSERT INTO ground (claim, premise) VALUES
  ('T6.R1', 'T6.S1'), ('T6.R1', 'T6.S2'),
  ('T6.R3', 'T6.S1'), ('T6.R3', 'T6.S5'), ('T6.R3', 'T6.R2'), ('T6.R4', 'T6.S3'),
  ('T6.R6', 'T6.S4'), ('T6.R6', 'T6.S5'), ('T6.R6', 'T6.R5'),
  ('T6.R7-applied', 'T6.R3'), ('T6.R7-applied', 'T6.R7'), ('T6.S5-date', 'T6.S5');
INSERT INTO thing VALUES
  ('T6.doc1', 'document', 'S1'), ('T6.doc2', 'document', 'S2'), ('T6.doc3', 'document', 'S3'),
  ('T6.doc4', 'document', 'S4'), ('T6.doc5', 'document', 'S5'),
  ('T6.mill', 'gift', 'gift of the mill'), ('T6.toll', 'gift', 'freedom from the toll'),
  ('T6.gift1083', 'gift', 'gift in 1083'), ('T6.adalwin', 'person', 'Bishop Adalwin'),
  ('T6.judge', 'person', 'the bishop''s judge'), ('T6.self', 'aspect', 'itself');
INSERT INTO quantity (id, subject, property, unit, whole) VALUES
  ('T6.doc1.written', 'T6.doc1', 'written', 'year', 1), ('T6.doc2.written', 'T6.doc2', 'written', 'year', 1),
  ('T6.doc3.written', 'T6.doc3', 'written', 'year', 1), ('T6.doc4.written', 'T6.doc4', 'written', 'year', 1),
  ('T6.doc5.written', 'T6.doc5', 'written', 'year', 1), ('T6.mill.year', 'T6.mill', 'made', 'year', 1);
-- R6 needs S4 to be certainly older than S1. The ground is the order, not R1 by name.
INSERT INTO ground_order (claim, earlier, later) VALUES ('T6.R6', 'T6.doc4.written', 'T6.doc1.written');
INSERT INTO linear VALUES
  ('T6.R1', 1168, 1181, '{"T6.doc1.written": 1}'), ('T6.R3', 1095, NULL, '{"T6.doc1.written": 1}'),
  ('T6.R4', NULL, 1310, '{"T6.doc1.written": 1}'), ('T6.S2', 1168, 1181, '{"T6.doc2.written": 1}'),
  ('T6.S3', 1310, 1310, '{"T6.doc3.written": 1}'), ('T6.S4', 1120, 1120, '{"T6.doc4.written": 1}'),
  ('T6.S5-date', 1107, NULL, '{"T6.doc5.written": 1}'), ('T6.R6', 1079, 1090, '{"T6.mill.year": 1}');
INSERT INTO statement (claim, subject, predicate, object, mode) VALUES
  ('T6.S1', 'T6.mill', 'given by', 'T6.adalwin', 'reports'), ('T6.S1', 'T6.toll', 'given by', 'T6.adalwin', 'reports'),
  ('T6.S1', 'T6.gift1083', 'given by', 'T6.adalwin', 'reports'), ('T6.S1', 'T6.doc1', 'dates itself', '1083', 'reports'),
  ('T6.S3', 'T6.mill', 'given by', 'T6.adalwin', 'reports'), ('T6.S3', 'T6.toll', 'given by', 'T6.adalwin', 'reports'),
  ('T6.S3', 'T6.gift1083', 'given by', 'T6.adalwin', 'reports'), ('T6.S4', 'T6.mill', 'given by', 'T6.adalwin', 'reports'),
  ('T6.S3', 'T6.S3', 'repeats', 'T6.S1', 'asserts'),
  ('T6.R4', 'T6.doc3', 'genuine as', 'T6.self', 'asserts'), ('T6.R4', 'T6.judge', 'saw', 'T6.doc1', 'asserts'),
  ('T6.R6', 'T6.mill', 'independently attested by', 'T6.S4', 'asserts');
INSERT INTO statement (claim, subject, predicate, object, truth) VALUES
  ('T6.R7-applied', 'T6.doc1', 'evidence for', 'T6.self', 0);
