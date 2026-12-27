-- events.md, case 2: the burnings of Oberrode. 'second' is the burning of S2, 'other' the other one of the two.
INSERT INTO stage VALUES ('E2', 0, 'S1 to S4'), ('E2', 1, 'S5 found');
INSERT INTO predicate (id, functional) VALUES ('describes', 0);
INSERT INTO claim (id, kind, author, text) VALUES
  ('E2.S1', 'source', NULL, 'Annals 1388: Oberrode burned this summer, four men perished'),
  ('E2.S2', 'source', NULL, 'Damage list 1388: seven houses burned on the Thursday after St James'),
  ('E2.S3', 'source', NULL, 'Letter 1389: burned twice last summer and no more'),
  ('E2.S4', 'source', NULL, 'Deposition 1421: my father burned to death when Oberrode burned'),
  ('E2.S5', 'source', NULL, 'Anniversary book: burned on the eve of St John 1388, four men perished'),
  ('E2.W1', 'rule', NULL, 'Burnings more than a month apart are two events'),
  ('E2.R1', 'interpretation', 'A', 'Burned exactly twice in summer 1388'),
  ('E2.R2', 'interpretation', 'A', 'S1 and S2 describe the same burning'),
  ('E2.R3', 'interpretation', 'B', 'S1 and S2 describe the two different burnings'),
  ('E2.R4', 'interpretation', 'A', 'The burning in S4 is one of the two'),
  ('E2.S4-S2', 'interpretation', NULL, 'The burning in S4 is that of S2'),
  ('E2.S4-other', 'interpretation', NULL, 'The burning in S4 is the other one'),
  ('E2.R5', 'interpretation', 'A', 'S1 and S5 describe the same burning'),
  ('E2.R6', 'interpretation', 'A', 'S1/S5 and S2 describe the two different burnings');
INSERT INTO assertion (claim, stage_from, stage_to)
  SELECT id, label IN ('S5', 'R5', 'R6'), CASE WHEN label IN ('R2', 'R3') THEN 1 END FROM claim WHERE case_id = 'E2';
INSERT INTO ground (claim, premise) VALUES
  ('E2.R1', 'E2.S3'), ('E2.R2', 'E2.S1'), ('E2.R2', 'E2.S2'), ('E2.R3', 'E2.S1'), ('E2.R3', 'E2.S2'), ('E2.R3', 'E2.R1'),
  ('E2.R4', 'E2.S4'), ('E2.R4', 'E2.R1'), ('E2.S4-S2', 'E2.S4'), ('E2.S4-other', 'E2.S4'),
  ('E2.R5', 'E2.S1'), ('E2.R5', 'E2.S5'), ('E2.R6', 'E2.R5'), ('E2.R6', 'E2.S2'), ('E2.R6', 'E2.R1'), ('E2.R6', 'E2.W1');
INSERT INTO choice VALUES
  ('E2.S1', 'E2.R1', 'Which burning does S1 describe?'), ('E2.S4', 'E2.R4', 'Which burning does S4 mean?');
INSERT INTO option (choice, claim) VALUES
  ('E2.S1', 'E2.R2'), ('E2.S1', 'E2.R3'), ('E2.S4', 'E2.S4-S2'), ('E2.S4', 'E2.S4-other');
INSERT INTO thing VALUES
  ('E2.second', 'burning', 'burning of S2'), ('E2.other', 'burning', 'the other burning'),
  ('E2.in-S1', 'report', 'burning in S1'), ('E2.in-S4', 'report', 'burning in S4'), ('E2.in-S5', 'report', 'burning in S5');
INSERT INTO statement (claim, subject, predicate, object, truth) VALUES
  ('E2.S1', 'E2.S1', 'describes', 'E2.in-S1', 1), ('E2.S2', 'E2.S2', 'describes', 'E2.second', 1),
  ('E2.S4', 'E2.S4', 'describes', 'E2.in-S4', 1), ('E2.S5', 'E2.S5', 'describes', 'E2.in-S5', 1),
  ('E2.R1', 'E2.second', 'same as', 'E2.other', 0),
  ('E2.R2', 'E2.in-S1', 'same as', 'E2.second', 1), ('E2.R3', 'E2.in-S1', 'same as', 'E2.other', 1),
  ('E2.S4-S2', 'E2.in-S4', 'same as', 'E2.second', 1), ('E2.S4-other', 'E2.in-S4', 'same as', 'E2.other', 1),
  ('E2.R5', 'E2.in-S1', 'same as', 'E2.in-S5', 1), ('E2.R6', 'E2.in-S1', 'same as', 'E2.other', 1);
INSERT INTO quantity (id, subject, property, unit, whole) VALUES
  ('E2.count', 'E2.oberrode', 'burnings', 'event', 1), ('E2.second.day', 'E2.second', 'day', 'day', 1),
  ('E2.other.day', 'E2.other', 'day', 'day', 1), ('E2.in-S1.day', 'E2.in-S1', 'day', 'day', 1),
  ('E2.in-S4.day', 'E2.in-S4', 'day', 'day', 1), ('E2.in-S5.day', 'E2.in-S5', 'day', 'day', 1),
  ('E2.in-S1.dead', 'E2.in-S1', 'dead', 'person', 1), ('E2.in-S5.dead', 'E2.in-S5', 'dead', 'person', 1),
  ('E2.second.houses', 'E2.second', 'houses', 'house', 1), ('E2.other.houses', 'E2.other', 'houses', 'house', 1),
  ('E2.houses', 'E2.oberrode', 'houses burned', 'house', 1);
INSERT INTO linear VALUES
  ('E2.R1', 2, 2, '{"E2.count": 1}'), ('E2.S2', 7, 7, '{"E2.second.houses": 1}'), ('E2.R1', 0, NULL, '{"E2.other.houses": 1}'),
  ('E2.R1', 0, 0, '{"E2.houses": 1, "E2.second.houses": -1, "E2.other.houses": -1}'),
  ('E2.S1', 4, 4, '{"E2.in-S1.dead": 1}'), ('E2.S5', 4, 4, '{"E2.in-S5.dead": 1}');
-- The case does not say which days summer covers, so only the year limits the day.
INSERT INTO linear SELECT 'E2.S1', min(day), max(day), '{"E2.in-S1.day": 1}' FROM calendar WHERE year = 1388;
INSERT INTO linear SELECT 'E2.S2', min(day), min(day), '{"E2.second.day": 1}' FROM calendar WHERE date > '1388-07-25' AND weekday = 'Thursday';
INSERT INTO linear SELECT 'E2.S5', day, day, '{"E2.in-S5.day": 1}' FROM calendar WHERE date = '1388-06-23';
