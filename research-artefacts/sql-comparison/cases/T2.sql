-- texts.md, case 2: a gap and an abbreviation that cannot be filled separately.
INSERT INTO stage VALUES ('T2', 0, 'S1 to S3'), ('T2', 1, 'S4 found, R6 made'), ('T2', 2, 'R7 refutes R6');
INSERT INTO predicate (id, functional) VALUES ('stands for', 1);
INSERT INTO claim (id, kind, author, text) VALUES
  ('T2.S1', 'source', NULL, 'Inscription: C VALERIVS SEVERVS / STATVAM D D / [gap] ET VARRONE MAG'),
  ('T2.S2', 'source', NULL, 'List of magistrates: Varro in years 12, 27 and 31'),
  ('T2.S3', 'source', NULL, 'Town law of year 20: statues by decree from this year on'),
  ('T2.S4', 'source', NULL, 'Stone fragment with the letters SO'),
  ('T2.R1', 'rule', NULL, 'The lost name is a colleague of Varro in S2 and fits a gap of 4 to 6 letters'),
  ('T2.R2', 'rule', NULL, 'D D is dono dedit or decreto decurionum, nothing else'),
  ('T2.R3', 'rule', NULL, 'Decreto decurionum is possible only from year 20 on'),
  ('T2.S2-celso', 'interpretation', NULL, 'The lost name is CELSO, year 12'),
  ('T2.S2-nerva', 'interpretation', NULL, 'The lost name is NERVA, year 27'),
  ('T2.S2-postvmiano', 'interpretation', NULL, 'The lost name is POSTVMIANO, year 31'),
  ('T2.R2-dono', 'interpretation', NULL, 'D D is dono dedit'),
  ('T2.R2-decreto', 'interpretation', NULL, 'D D is decreto decurionum'),
  ('T2.R3-applied', 'interpretation', NULL, 'The statue was set up in year 20 or later'),
  ('T2.R4', 'position', 'Brenn', 'CELSO, dono dedit'),
  ('T2.R5', 'position', 'Iwen', 'NERVA, decreto decurionum'),
  ('T2.R6', 'interpretation', 'Tolm', 'S4 joins directly before ET, the lost name ended in SO'),
  ('T2.R7', 'interpretation', 'laboratory', 'S4 is a different marble and does not belong to S1');
INSERT INTO assertion (claim, stage_from, stage_to) VALUES
  ('T2.S1', 0, NULL), ('T2.S2', 0, NULL), ('T2.S3', 0, NULL), ('T2.S4', 1, NULL),
  ('T2.R1', 0, NULL), ('T2.R2', 0, NULL), ('T2.R3', 0, NULL),
  ('T2.S2-celso', 0, NULL), ('T2.S2-nerva', 0, NULL), ('T2.S2-postvmiano', 0, NULL),
  ('T2.R2-dono', 0, NULL), ('T2.R2-decreto', 0, NULL), ('T2.R3-applied', 0, NULL),
  ('T2.R4', 0, NULL), ('T2.R5', 0, NULL), ('T2.R6', 1, 2), ('T2.R7', 2, NULL);
INSERT INTO ground (claim, premise) VALUES
  ('T2.R1', 'T2.S1'), ('T2.R3', 'T2.S3'),
  ('T2.S2-celso', 'T2.S2'), ('T2.S2-nerva', 'T2.S2'), ('T2.S2-postvmiano', 'T2.S2'),
  ('T2.R3-applied', 'T2.R2-decreto'), ('T2.R3-applied', 'T2.R3'),
  ('T2.R4', 'T2.S2-celso'), ('T2.R4', 'T2.R2-dono'),
  ('T2.R5', 'T2.S2-nerva'), ('T2.R5', 'T2.R2-decreto'),
  ('T2.R6', 'T2.S4');
INSERT INTO choice VALUES
  ('T2.name', 'T2.R1', 'Which name stood in the gap?'),
  ('T2.dd', 'T2.R2', 'What does D D stand for?');
INSERT INTO option (choice, claim) VALUES
  ('T2.name', 'T2.S2-celso'), ('T2.name', 'T2.S2-nerva'), ('T2.name', 'T2.S2-postvmiano'),
  ('T2.dd', 'T2.R2-dono'), ('T2.dd', 'T2.R2-decreto');
INSERT INTO quantity (id, subject, property, unit, whole) VALUES
  ('T2.gap.length', 'T2.gap', 'length', 'letter', 1), ('T2.statue.year', 'T2.statue', 'set up', 'local year', 1);
INSERT INTO statement (claim, subject, predicate, object) VALUES
  ('T2.S2-celso', 'T2.gap', 'reads', 'CELSO'), ('T2.S2-nerva', 'T2.gap', 'reads', 'NERVA'),
  ('T2.S2-postvmiano', 'T2.gap', 'reads', 'POSTVMIANO'),
  ('T2.R2-dono', 'T2.dd', 'stands for', 'dono dedit'),
  ('T2.R2-decreto', 'T2.dd', 'stands for', 'decreto decurionum'),
  ('T2.R6', 'T2.gap/1', 'letter', 'O'), ('T2.R6', 'T2.gap/2', 'letter', 'S');
INSERT INTO linear VALUES
  ('T2.R1', 4, 6, '{"T2.gap.length": 1}'),
  ('T2.S2-celso', 12, 12, '{"T2.statue.year": 1}'), ('T2.S2-nerva', 27, 27, '{"T2.statue.year": 1}'),
  ('T2.S2-postvmiano', 31, 31, '{"T2.statue.year": 1}'), ('T2.R3-applied', 20, NULL, '{"T2.statue.year": 1}');
