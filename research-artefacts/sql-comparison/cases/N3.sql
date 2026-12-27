-- quantities.md, case 3: three days after the fire.
INSERT INTO stage VALUES
  ('N3', 0, 'S1 to S5'), ('N3', 1, 'S6 found'), ('N3', 2, 'R1 replaced, S6 known'), ('N3', 3, 'R1 replaced, S6 not known');
INSERT INTO claim (id, kind, author, text) VALUES
  ('N3.S1', 'source', NULL, 'Court book, 20 February 1346: destroyed in this year in the great fire'),
  ('N3.S2', 'source', NULL, 'Charter in the town hall, 3 November, fifth year of our rule'),
  ('N3.S3', 'source', NULL, 'Count Adolf succeeded on 1 December 1342'),
  ('N3.S4', 'source', NULL, 'Town hall burned; on the third day after the fire the bishop came'),
  ('N3.S5', 'source', NULL, 'Arrivals of the bishop: 5 June 1346, 12 November 1346, 14 January 1347, 8 May 1347'),
  ('N3.S6', 'source', NULL, 'The fire began on a Friday and was put out that day'),
  ('N3.R1', 'interpretation', 'editor', 'The court book begins the year on 25 March'),
  ('N3.R1b', 'interpretation', NULL, 'The court book begins the year on 1 January'),
  ('N3.R2', 'interpretation', NULL, 'S1, S4 and S6 speak of one fire of one day'),
  ('N3.R3', 'rule', NULL, 'In this year: the current book year up to the day of the entry'),
  ('N3.R4', 'interpretation', NULL, 'S3 is dated in modern reckoning'),
  ('N3.R5', 'interpretation', 'A', 'Years of rule are calendar years, 1342 is the first'),
  ('N3.R6', 'interpretation', 'B', 'Years of rule begin on the day of succession'),
  ('N3.R7', 'interpretation', 'A', 'The hall in S2 is the one that later burned'),
  ('N3.R8', 'interpretation', 'B', 'The hall in S2 was rebuilt after the fire'),
  ('N3.R9', 'rule', NULL, 'Third day is counted inclusively or exclusively'),
  ('N3.R9-inclusive', 'interpretation', NULL, 'Arrival two days after the fire'),
  ('N3.R9-exclusive', 'interpretation', NULL, 'Arrival three days after the fire'),
  ('N3.R10', 'interpretation', 'editor', 'S5 lists every arrival in 1346 and 1347');
-- One option for each arrival listed in S5.
INSERT INTO claim (id, kind, text)
  SELECT 'N3.S5-' || value, 'interpretation', 'The arrival after the fire was that of ' || value
  FROM json_each('["1346-06-05", "1346-11-12", "1347-01-14", "1347-05-08"]');
INSERT INTO assertion (claim, stage_from, stage_to)
  SELECT id, CASE label WHEN 'S6' THEN 1 WHEN 'R1b' THEN 2 ELSE 0 END,
         CASE label WHEN 'S6' THEN 3 WHEN 'R1' THEN 2 END
  FROM claim WHERE case_id = 'N3';
INSERT INTO claim (id, kind, text) VALUES ('N3.S6-read', 'reading', 'The fire was on a Friday');
INSERT INTO assertion (claim) VALUES ('N3.S6-read');
INSERT INTO ground (claim, premise) VALUES
  ('N3.R3', 'N3.S1'), ('N3.R3', 'N3.R2'), ('N3.R4', 'N3.S3'),
  ('N3.R5', 'N3.S2'), ('N3.R5', 'N3.S3'), ('N3.R5', 'N3.R4'), ('N3.R6', 'N3.S2'), ('N3.R6', 'N3.S3'), ('N3.R6', 'N3.R4'),
  ('N3.R7', 'N3.S2'), ('N3.R7', 'N3.S4'), ('N3.R8', 'N3.S2'), ('N3.R8', 'N3.S4'), ('N3.R9', 'N3.S4'), ('N3.R9', 'N3.R2'),
  ('N3.R10', 'N3.S5'), ('N3.S6-read', 'N3.S6'), ('N3.S6-read', 'N3.R2');
INSERT INTO ground (claim, premise) SELECT id, 'N3.S5' FROM claim WHERE id GLOB 'N3.S5-*';
INSERT INTO choice VALUES
  ('N3.rule', NULL, 'How are years of rule counted?'), ('N3.hall', NULL, 'Which hall does S2 mean?'),
  ('N3.third', 'N3.R9', 'How is the third day counted?'), ('N3.arrival', 'N3.R10', 'Which arrival followed the fire?');
INSERT INTO option (choice, claim) VALUES
  ('N3.rule', 'N3.R5'), ('N3.rule', 'N3.R6'), ('N3.hall', 'N3.R7'), ('N3.hall', 'N3.R8'),
  ('N3.third', 'N3.R9-inclusive'), ('N3.third', 'N3.R9-exclusive');
INSERT INTO option (choice, claim) SELECT 'N3.arrival', id FROM claim WHERE id GLOB 'N3.S5-*';
INSERT INTO quantity (id, subject, property, unit, whole) VALUES
  ('N3.entry', 'N3.entry', 'written', 'day', 1), ('N3.bookyear', 'N3.courtbook', 'begin of 1346', 'day', 1),
  ('N3.charter', 'N3.charter', 'written', 'day', 1), ('N3.fire', 'N3.fire', 'day', 'day', 1),
  ('N3.arrival', 'N3.bishop', 'arrival', 'day', 1), ('N3.offset', 'N3.bishop', 'days after the fire', 'days', 1),
  ('N3.week', 'N3.fire', 'week', 'week', 1);
INSERT INTO dating VALUES
  ('N3.S1', 'N3.entry', 'N3.courtbook', 1346, 2, 20), ('N3.R3', 'N3.bookyear', 'N3.courtbook', 1346, NULL, NULL),
  ('N3.S2', 'N3.charter', 'N3.rule', 5, 11, 3);
INSERT INTO reckoning VALUES
  ('N3.R1', 'N3.courtbook', 0, 3, 25), ('N3.R1b', 'N3.courtbook', 0, 1, 1),
  ('N3.R5', 'N3.rule', 1341, 1, 1), ('N3.R6', 'N3.rule', 1341, 12, 1);
INSERT INTO linear VALUES
  ('N3.R3', 0, NULL, '{"N3.fire": 1, "N3.bookyear": -1}'), ('N3.R3', NULL, 0, '{"N3.fire": 1, "N3.entry": -1}'),
  ('N3.R7', 0, NULL, '{"N3.fire": 1, "N3.charter": -1}'), ('N3.R8', NULL, 0, '{"N3.fire": 1, "N3.charter": -1}'),
  ('N3.R9', 0, 0, '{"N3.arrival": 1, "N3.fire": -1, "N3.offset": -1}'),
  ('N3.R9-inclusive', 2, 2, '{"N3.offset": 1}'), ('N3.R9-exclusive', 3, 3, '{"N3.offset": 1}'),
  ('N3.S6-read', 4, 4, '{"N3.fire": 1, "N3.week": -7}');                  -- day number modulo 7 is 4 on a Friday
INSERT INTO linear
  SELECT 'N3.S5-' || date, day, day, '{"N3.arrival": 1}' FROM calendar
  WHERE 'N3.S5-' || date IN (SELECT claim FROM option WHERE choice = 'N3.arrival');
