-- places.md, case 3: half a mile from Marken. Positions in metres from the old church site.
INSERT INTO stage VALUES ('P3', 0, 'S1 to S5'), ('P3', 1, 'S6 and R6'), ('P3', 2, 'S7 and R7'), ('P3', 3, 'R6 withdrawn');
INSERT INTO predicate (id, functional) VALUES ('uses unit', 1), ('measures from', 1);
INSERT INTO claim (id, kind, author, text) VALUES
  ('P3.S1', 'source', NULL, 'Letter: the gallows stand half a mile from the church on the road to Tolz, beyond the brook'),
  ('P3.S2', 'source', NULL, 'The land mile has 4000 rods'), ('P3.S3', 'source', NULL, 'The small mile has 3000 rods'),
  ('P3.S4', 'source', NULL, 'Church burned 1601, new one consecrated 1604 further out'),
  ('P3.S5', 'source', NULL, 'Survey: new church at 400 m, brook at 3150 m'),
  ('P3.S6', 'source', NULL, 'Excavation: gallows at 3400 m'), ('P3.S7', 'source', NULL, 'Cover of the letter, 1595'),
  ('P3.W1', 'rule', NULL, 'One rod is 1.875 m'), ('P3.W2', 'rule', NULL, 'Half a mile is accurate to 10 per cent'),
  ('P3.W3', 'rule', NULL, 'The brook kept its course'), ('P3.W4', 'rule', NULL, 'One gallows, always at one spot'),
  ('P3.W5', 'rule', NULL, 'The church is the one standing at the time, none is meant between 1601 and 1604'),
  ('P3.R1', 'interpretation', 'editor', 'The writer uses the land mile'),
  ('P3.R2', 'interpretation', 'editor', 'The writer uses the small mile'),
  ('P3.R3', 'interpretation', 'editor', 'Written before the fire of 1601, counted from the old church'),
  ('P3.R4', 'interpretation', 'editor', 'Written in or after 1604, counted from the new church'),
  ('P3.R5', 'interpretation', 'editor', 'The gallows stood beyond 3150 m'),
  ('P3.R6', 'interpretation', 'editor', 'The gallows stood at 3400 m'),
  ('P3.R7', 'interpretation', 'editor', 'The letter dates from 1595');
INSERT INTO assertion (claim, stage_from, stage_to)
  SELECT id, CASE WHEN label IN ('S6', 'R6') THEN 1 WHEN label IN ('S7', 'R7') THEN 2 ELSE 0 END,
         CASE label WHEN 'R6' THEN 3 END
  FROM claim WHERE case_id = 'P3';
INSERT INTO ground (claim, premise) VALUES
  ('P3.R1', 'P3.S1'), ('P3.R1', 'P3.S2'), ('P3.R2', 'P3.S1'), ('P3.R2', 'P3.S3'),
  ('P3.R3', 'P3.S1'), ('P3.R3', 'P3.S4'), ('P3.R4', 'P3.S1'), ('P3.R4', 'P3.S4'), ('P3.R4', 'P3.S5'),
  ('P3.R5', 'P3.S1'), ('P3.R5', 'P3.S5'), ('P3.R5', 'P3.W3'), ('P3.R6', 'P3.S6'), ('P3.R6', 'P3.W4'),
  ('P3.R7', 'P3.S7');
INSERT INTO choice VALUES ('P3.mile', NULL, 'Which mile?'), ('P3.church', 'P3.W5', 'Which church?');
INSERT INTO option (choice, claim) VALUES
  ('P3.mile', 'P3.R1'), ('P3.mile', 'P3.R2'), ('P3.church', 'P3.R3'), ('P3.church', 'P3.R4');
INSERT INTO quantity (id, subject, property, unit) VALUES
  ('P3.mile', 'P3.letter', 'mile', 'rod'), ('P3.nominal', 'P3.letter', 'stated distance', 'm'),
  ('P3.actual', 'P3.letter', 'actual distance', 'm'), ('P3.start', 'P3.letter', 'start of distance', 'm'),
  ('P3.position', 'P3.gallows', 'position', 'm'), ('P3.written', 'P3.letter', 'written', 'year');
INSERT INTO linear VALUES
  ('P3.R1', 4000, 4000, '{"P3.mile": 1}'), ('P3.R2', 3000, 3000, '{"P3.mile": 1}'),
  ('P3.W1', 0, 0, '{"P3.nominal": 1, "P3.mile": -0.9375}'),               -- half a mile at 1.875 m per rod
  ('P3.W2', 0, NULL, '{"P3.actual": 10, "P3.nominal": -9}'), ('P3.W2', NULL, 0, '{"P3.actual": 10, "P3.nominal": -11}'),
  ('P3.S1', 0, 0, '{"P3.position": 1, "P3.start": -1, "P3.actual": -1}'),
  ('P3.R3', 0, 0, '{"P3.start": 1}'), ('P3.R3', NULL, 1601, '{"P3.written": 1}'),
  ('P3.R4', 400, 400, '{"P3.start": 1}'), ('P3.R4', 1604, NULL, '{"P3.written": 1}'),
  ('P3.R5', 3150, NULL, '{"P3.position": 1}'), ('P3.R6', 3400, 3400, '{"P3.position": 1}'),
  ('P3.R7', 1595, 1595, '{"P3.written": 1}');
INSERT INTO statement (claim, subject, predicate, object) VALUES
  ('P3.R1', 'P3.letter', 'uses unit', 'land mile'), ('P3.R2', 'P3.letter', 'uses unit', 'small mile'),
  ('P3.R3', 'P3.letter', 'measures from', 'old church'), ('P3.R4', 'P3.letter', 'measures from', 'new church');
