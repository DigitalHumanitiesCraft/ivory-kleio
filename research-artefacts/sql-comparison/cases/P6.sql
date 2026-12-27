-- places.md, case 6: which house is the chapel of St Gall?
INSERT INTO stage VALUES ('P6', 0, 'before S8'), ('P6', 1, 'S8 found, R4 withdrawn');
INSERT INTO predicate (id, functional) VALUES ('stands at', 1), ('owes', 0), ('lies', 0), ('is', 0), ('holder', 1);
INSERT INTO claim (id, kind, author, text) VALUES
  ('P6.S1', 'source', NULL, 'Foundation 1350 at the North Gate; whoever holds the chapel gives a pound of wax'),
  ('P6.S2', 'source', NULL, 'Decree 1421: all rights and duties pass to a room in the hospital'),
  ('P6.S3', 'source', NULL, 'Town account 1422: bought the old chapel as a salt house'),
  ('P6.S4', 'source', NULL, 'Chronicle 1530: burned down to the cellar, walls removed'),
  ('P6.S5', 'source', NULL, 'Town account 1533: new weigh house on the old cellar'),
  ('P6.S6', 'source', NULL, 'Wax register 1560: from St Gall''s chapel 1 pound'),
  ('P6.S7', 'source', NULL, 'Travel diary 1588: the weigh house is the old chapel, people say'),
  ('P6.S8', 'source', NULL, 'Town account 1484: new cellar dug under the salt house'),
  ('P6.W1', 'rule', NULL, 'Same bearer of rights, shared masonry and same plot are three things'),
  ('P6.W2', 'rule', NULL, 'Same rights and same plot pass along a chain, shared masonry does not'),
  ('P6.W3', 'rule', NULL, 'Weigh house unchanged in 1588, hospital chapel existed in 1560'),
  ('P6.R1', 'interpretation', 'editor', 'The hospital chapel is the chapel of 1350 as bearer of rights'),
  ('P6.R2', 'interpretation', 'editor', 'The salt house is the chapel in masonry and plot, not in rights'),
  ('P6.R3', 'interpretation', 'editor', 'Salt house and weigh house share the cellar and nothing else, and the plot'),
  ('P6.R4', 'assumption', 'editor', 'The cellar was built with the chapel in 1350'),
  ('P6.R5', 'interpretation', 'editor', 'The weigh house contains masonry of 1350'),
  ('P6.R6', 'interpretation', 'townspeople', 'It was said in 1588 that the weigh house is the old chapel'),
  ('P6.R7', 'interpretation', 'editor', 'The cellar dates from 1484');
INSERT INTO assertion (claim, stage_from, stage_to)
  SELECT id, label IN ('S8', 'R7'), CASE label WHEN 'R4' THEN 1 END FROM claim WHERE case_id = 'P6';
INSERT INTO ground (claim, premise) VALUES
  ('P6.R1', 'P6.S1'), ('P6.R1', 'P6.S2'), ('P6.R2', 'P6.S2'), ('P6.R2', 'P6.S3'),
  ('P6.R3', 'P6.S4'), ('P6.R3', 'P6.S5'), ('P6.R4', 'P6.S5'), ('P6.R4', 'P6.S3'),
  ('P6.R5', 'P6.R3'), ('P6.R5', 'P6.R4'), ('P6.R6', 'P6.S7'), ('P6.R7', 'P6.S8');
INSERT INTO predicate (id, inverse, family, coexist) VALUES
  ('same rights', 'same rights', 'sameness', 0), ('same plot', 'same plot', 'sameness', 0),
  ('shares masonry', 'shares masonry', 'sameness', 0),
  ('has part', 'part of', 'composition', 1), ('part of', 'has part', 'composition', 1);
INSERT INTO chain VALUES
  ('same rights', 'same rights', 'same rights', 'P6.W2'), ('same plot', 'same plot', 'same plot', 'P6.W2'),
  ('has part', 'part of', 'shares masonry', 'P6.W1'), ('same rights', 'owes', 'owes', 'P6.S1');
INSERT INTO thing VALUES
  ('P6.chapel', 'house', 'chapel of 1350'), ('P6.hospital', 'house', 'hospital chapel'),
  ('P6.salt', 'house', 'salt house'), ('P6.weigh', 'house', 'weigh house'),
  ('P6.walls', 'part', 'walls of 1350'), ('P6.cellar', 'part', 'cellar'), ('P6.newwalls', 'part', 'walls of 1533'),
  ('P6.wax', 'duty', 'a pound of wax a year'), ('P6.above', 'level', 'above ground'),
  ('P6.gate', 'place', 'North Gate'), ('P6.river', 'place', 'hospital by the river');
INSERT INTO quantity (id, subject, property, unit, whole) VALUES
  ('P6.chapel.begin', 'P6.chapel', 'begin', 'year', 1), ('P6.chapel.end', 'P6.chapel', 'end', 'year', 1),
  ('P6.hospital.begin', 'P6.hospital', 'begin', 'year', 1), ('P6.hospital.end', 'P6.hospital', 'end', 'year', 1),
  ('P6.salt.begin', 'P6.salt', 'begin', 'year', 1), ('P6.salt.end', 'P6.salt', 'end', 'year', 1),
  ('P6.weigh.begin', 'P6.weigh', 'begin', 'year', 1), ('P6.weigh.end', 'P6.weigh', 'end', 'year', 1),
  ('P6.walls.begin', 'P6.walls', 'begin', 'year', 1), ('P6.walls.end', 'P6.walls', 'end', 'year', 1),
  ('P6.cellar.begin', 'P6.cellar', 'begin', 'year', 1), ('P6.newwalls.begin', 'P6.newwalls', 'begin', 'year', 1);
INSERT INTO linear VALUES
  ('P6.S1', 1350, 1350, '{"P6.chapel.begin": 1}'), ('P6.S1', 1350, 1350, '{"P6.walls.begin": 1}'),
  ('P6.S2', 1421, 1421, '{"P6.chapel.end": 1}'), ('P6.S2', 1421, 1421, '{"P6.hospital.begin": 1}'),
  ('P6.S3', 1422, 1422, '{"P6.salt.begin": 1}'), ('P6.S4', 1530, 1530, '{"P6.salt.end": 1}'),
  ('P6.S4', 1530, 1530, '{"P6.walls.end": 1}'), ('P6.S5', 1533, 1533, '{"P6.weigh.begin": 1}'),
  ('P6.S5', 1533, 1533, '{"P6.newwalls.begin": 1}'), ('P6.W3', 1588, NULL, '{"P6.weigh.end": 1}'),
  ('P6.W3', 1560, NULL, '{"P6.hospital.end": 1}'), ('P6.R4', 1350, 1350, '{"P6.cellar.begin": 1}'),
  ('P6.R7', 1484, 1484, '{"P6.cellar.begin": 1}');
INSERT INTO statement (claim, subject, predicate, object, truth) VALUES
  ('P6.S1', 'P6.chapel', 'stands at', 'P6.gate', 1), ('P6.S2', 'P6.hospital', 'stands at', 'P6.river', 1),
  ('P6.S3', 'P6.salt', 'stands at', 'P6.gate', 1), ('P6.S5', 'P6.weigh', 'stands at', 'P6.gate', 1),
  ('P6.S1', 'P6.chapel', 'owes', 'P6.wax', 1), ('P6.S1', 'P6.chapel', 'has part', 'P6.walls', 1),
  ('P6.S1', 'P6.walls', 'lies', 'P6.above', 1), ('P6.S5', 'P6.newwalls', 'lies', 'P6.above', 1),
  ('P6.R1', 'P6.hospital', 'same rights', 'P6.chapel', 1),
  ('P6.R2', 'P6.salt', 'has part', 'P6.walls', 1), ('P6.R2', 'P6.salt', 'same plot', 'P6.chapel', 1),
  ('P6.R2', 'P6.salt', 'same rights', 'P6.chapel', 0),
  ('P6.R3', 'P6.salt', 'has part', 'P6.cellar', 1), ('P6.R3', 'P6.weigh', 'has part', 'P6.cellar', 1),
  ('P6.R3', 'P6.weigh', 'has part', 'P6.newwalls', 1), ('P6.R3', 'P6.weigh', 'same plot', 'P6.salt', 1),
  ('P6.R4', 'P6.chapel', 'has part', 'P6.cellar', 1), ('P6.R5', 'P6.weigh', 'shares masonry', 'P6.chapel', 1);
INSERT INTO statement (claim, subject, predicate, object, mode) VALUES
  ('P6.S6', 'P6.chapel', 'owes', 'P6.wax', 'reports'), ('P6.S7', 'P6.weigh', 'is', 'P6.chapel', 'reports');
-- S6 names the payer by a name that has belonged to the hospital chapel since 1421.
INSERT INTO claim (id, kind, text) VALUES ('P6.S6-read', 'reading', 'The hospital chapel paid the wax in 1560');
INSERT INTO assertion (claim) VALUES ('P6.S6-read');
INSERT INTO ground (claim, premise) VALUES ('P6.S6-read', 'P6.S6'), ('P6.S6-read', 'P6.R1');
INSERT INTO statement (claim, subject, predicate, object) VALUES ('P6.S6-read', 'P6.hospital', 'owes', 'P6.wax');
INSERT INTO closed (claim, predicate, subject, object) VALUES
  ('P6.R1', 'same rights', NULL, 'P6.chapel'), ('P6.R3', 'has part', 'P6.weigh', NULL),
  ('P6.S1', 'owes', NULL, 'P6.wax');
