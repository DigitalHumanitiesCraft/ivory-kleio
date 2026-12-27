-- events.md, case 1: the mill sale.
INSERT INTO stage VALUES ('E1', 0, 'S1 to S3'), ('E1', 1, 'S4 found, R4 withdrawn');
INSERT INTO predicate (id, functional) VALUES ('remainder settled by', 1);
INSERT INTO claim (id, kind, author, text) VALUES
  ('E1.S1', 'source', NULL, 'Sale charter, 16 October 1412'), ('E1.S2', 'source', NULL, 'Account book of the hospital, 1412'),
  ('E1.S3', 'source', NULL, 'Court book 1415, complaint of Adelheit'), ('E1.S4', 'source', NULL, 'Letter of Ulrich Sailer, 1413'),
  ('E1.R1', 'interpretation', 'A', 'S1, S2 and S3 speak of one sale'), ('E1.R2', 'interpretation', 'A', 'Cunrat was the seller'),
  ('E1.R3', 'interpretation', 'A', 'The hospital was the buyer, Ulrich its proxy'),
  ('E1.R4', 'interpretation', 'B', 'Ulrich Sailer was the buyer in his own right'),
  ('E1.R5', 'interpretation', 'A', 'Adelheit consented'), ('E1.R6', 'interpretation', 'B', 'Adelheit was not asked'),
  ('E1.R7', 'interpretation', 'A', 'Haintz Vogel the guarantor and the witness are one person'),
  ('E1.R8', 'interpretation', 'A', 'Burkart acted only as sealer'),
  ('E1.S4-mill', 'interpretation', 'A and B', 'The mill of S4 is the mill of S1'),
  ('E1.S2-read', 'reading', NULL, '36 pounds to Pfister for the mill, 2 to Ulrich for his trouble');
INSERT INTO assertion (claim, stage_from, stage_to)
  SELECT id, label IN ('S4', 'S4-mill'), CASE label WHEN 'R4' THEN 1 END FROM claim WHERE case_id = 'E1';
INSERT INTO ground (claim, line, premise) VALUES
  ('E1.R1', 1, 'E1.S1'), ('E1.R1', 1, 'E1.S2'), ('E1.R1', 1, 'E1.S3'),
  ('E1.R2', 1, 'E1.S1'), ('E1.R2', 2, 'E1.S2'), ('E1.R2', 2, 'E1.R1'),
  ('E1.R3', 1, 'E1.S1'), ('E1.R3', 2, 'E1.S2'), ('E1.R3', 2, 'E1.R1'), ('E1.R3', 3, 'E1.S4'), ('E1.R3', 3, 'E1.S4-mill'),
  ('E1.R4', 1, 'E1.S3'), ('E1.R4', 1, 'E1.R1'), ('E1.R5', 1, 'E1.S1'), ('E1.R6', 1, 'E1.S3'), ('E1.R6', 1, 'E1.R1'),
  ('E1.R7', 1, 'E1.S1'), ('E1.R8', 1, 'E1.S1'), ('E1.S4-mill', 1, 'E1.S4'), ('E1.S2-read', 1, 'E1.S2'), ('E1.S2-read', 1, 'E1.R1');
INSERT INTO choice VALUES ('E1.buyer', NULL, 'Who was the buyer?'), ('E1.consent', NULL, 'Did Adelheit consent?');
INSERT INTO option (choice, claim) VALUES
  ('E1.buyer', 'E1.R3'), ('E1.buyer', 'E1.R4'), ('E1.consent', 'E1.R5'), ('E1.consent', 'E1.R6');
INSERT INTO thing VALUES
  ('E1.sale', 'sale', 'sale of the mill'), ('E1.cunrat', 'person', 'Cunrat Pfister'), ('E1.adelheit', 'person', 'Adelheit'),
  ('E1.ulrich', 'person', 'Ulrich Sailer'), ('E1.haintz-guarantor', 'person', 'Haintz Vogel'),
  ('E1.haintz-witness', 'person', 'Haintz Vogel'), ('E1.peter', 'person', 'Peter Smit'),
  ('E1.burkart', 'person', 'Burkart'), ('E1.hospital', 'institution', 'hospital');
INSERT INTO predicate (id, functional, family) VALUES
  ('seller', 1, 'role'), ('buyer', 1, 'role'), ('proxy', 0, 'role'), ('guarantor', 0, 'role'), ('witness', 0, 'role'),
  ('sealer', 0, 'role'), ('consenting', 0, 'role');
INSERT INTO statement (claim, subject, predicate, object, truth, mode) VALUES
  ('E1.S1', 'E1.sale', 'seller', 'E1.cunrat', 1, 'reports'), ('E1.S1', 'E1.sale', 'consenting', 'E1.adelheit', 1, 'reports'),
  ('E1.S1', 'E1.sale', 'proxy', 'E1.ulrich', 1, 'reports'), ('E1.S1', 'E1.sale', 'buyer', 'E1.hospital', 1, 'reports'),
  ('E1.S1', 'E1.sale', 'guarantor', 'E1.haintz-guarantor', 1, 'reports'),
  ('E1.S1', 'E1.sale', 'witness', 'E1.haintz-witness', 1, 'reports'), ('E1.S1', 'E1.sale', 'witness', 'E1.peter', 1, 'reports'),
  ('E1.S1', 'E1.sale', 'sealer', 'E1.burkart', 1, 'reports'),
  ('E1.S3', 'E1.sale', 'buyer', 'E1.ulrich', 1, 'reports'), ('E1.S3', 'E1.sale', 'consenting', 'E1.adelheit', 0, 'reports'),
  ('E1.S4', 'E1.sale', 'buyer', 'E1.hospital', 1, 'reports'),
  ('E1.R2', 'E1.sale', 'seller', 'E1.cunrat', 1, 'asserts'), ('E1.R3', 'E1.sale', 'buyer', 'E1.hospital', 1, 'asserts'),
  ('E1.R3', 'E1.sale', 'proxy', 'E1.ulrich', 1, 'asserts'), ('E1.R4', 'E1.sale', 'buyer', 'E1.ulrich', 1, 'asserts'),
  ('E1.R5', 'E1.sale', 'consenting', 'E1.adelheit', 1, 'asserts'), ('E1.R6', 'E1.sale', 'consenting', 'E1.adelheit', 0, 'asserts'),
  ('E1.R7', 'E1.haintz-guarantor', 'same as', 'E1.haintz-witness', 1, 'asserts'),
  ('E1.R8', 'E1.sale', 'sealer', 'E1.burkart', 1, 'asserts');
INSERT INTO quantity (id, subject, property, unit) VALUES
  ('E1.agreed', 'E1.sale', 'agreed price', 'lb'), ('E1.paid', 'E1.sale', 'recorded payment', 'lb'),
  ('E1.received', 'E1.sale', 'received by the seller', 'lb'), ('E1.open', 'E1.sale', 'agreed but not recorded as paid', 'lb'),
  ('E1.fee', 'E1.sale', 'fee to the proxy', 'lb');
INSERT INTO linear VALUES
  ('E1.S1', 40, 40, '{"E1.agreed": 1}'), ('E1.S2-read', 36, 36, '{"E1.paid": 1}'), ('E1.S2-read', 2, 2, '{"E1.fee": 1}'),
  ('E1.S2-read', 0, NULL, '{"E1.received": 1, "E1.paid": -1}'),
  ('E1.R1', 0, 0, '{"E1.open": 1, "E1.agreed": -1, "E1.paid": 1}');
