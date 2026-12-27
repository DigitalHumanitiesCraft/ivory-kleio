-- Stages that the case texts do not have, to test that consequences follow by themselves.
INSERT INTO stage VALUES
  ('E1', 2, 'probe: R7 withdrawn'), ('E1', 3, 'probe: R1 withdrawn, R4 asserted again, S4 unknown'),
  ('H5', 2, 'probe: R3 withdrawn'), ('P6', 2, 'probe: R4 withdrawn, S8 unknown'), ('E2', 2, 'probe: R2 and R3 not withdrawn');
UPDATE assertion SET stage_to = 2 WHERE claim IN ('E1.R7', 'H5.R3', 'P6.S8', 'P6.R7');
UPDATE assertion SET stage_to = 3 WHERE claim IN ('E1.R1', 'E1.S4', 'E1.S4-mill');
INSERT INTO assertion (claim, stage_from) VALUES ('E1.R4', 3), ('E2.R2', 2), ('E2.R3', 2);
