-- Extension of an existing case by rows only: a third mile as a new option of an existing
-- choice, and the length of the rod, so far a fixed rule, as a new open choice.
INSERT INTO claim (id, kind, text) VALUES
  ('P3.S8', 'source', 'The post mile has 6000 rods'),
  ('P3.R2b', 'interpretation', 'The writer uses the post mile'),
  ('P3.W1b', 'rule', 'One rod is 1.5 m');
INSERT INTO assertion (claim) VALUES ('P3.S8'), ('P3.R2b'), ('P3.W1b');
INSERT INTO ground (claim, premise) VALUES ('P3.R2b', 'P3.S1'), ('P3.R2b', 'P3.S8');
INSERT INTO choice VALUES ('P3.rod', NULL, 'How long is a rod?');
INSERT INTO option (choice, claim) VALUES ('P3.mile', 'P3.R2b'), ('P3.rod', 'P3.W1'), ('P3.rod', 'P3.W1b');
INSERT INTO linear VALUES
  ('P3.R2b', 6000, 6000, '{"P3.mile": 1}'), ('P3.W1b', 0, 0, '{"P3.nominal": 1, "P3.mile": -0.75}');
INSERT INTO statement (claim, subject, predicate, object) VALUES ('P3.R2b', 'P3.letter', 'uses unit', 'post mile');
