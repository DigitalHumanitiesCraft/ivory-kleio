-- question: N1.1
-- 'read' means that a reading of the source states the amount, not only an inference.
INSERT INTO result (question, world, item, value, claims)
SELECT 'N1.1', w.world, t.label,
  r.text || CASE WHEN r.high IS NULL OR r.low IS NULL THEN ''
    WHEN EXISTS (SELECT 1 FROM term x JOIN restriction s ON s.id = x.restriction
                 JOIN claim c ON c.id = s.claim AND c.kind = 'reading'
                 JOIN holds h ON h.world = w.world AND h.claim = c.id
                 WHERE x.quantity = r.quantity) THEN ', read'
    ELSE ', inferred' END,
  r.claims
FROM possible w
JOIN thing t ON t.kind = 'quarter'
JOIN range r ON r.world = w.world AND r.subject = t.id AND r.property = 'receipt'
WHERE w.case_id = 'N1' AND w.stage = :stage;

-- question: N1.2
INSERT INTO result (question, world, item, value, claims)
SELECT 'N1.2', w.world, 'year', r.text, r.claims
FROM possible w JOIN range r ON r.world = w.world AND r.quantity = 'N1.year'
WHERE w.case_id = 'N1' AND w.stage = :stage;

-- question: N1.3
-- A quarter can be the highest unless another one certainly brought more.
INSERT INTO result (question, world, item, value, claims)
WITH receipt AS (
  SELECT w.world, t.label, r.*
  FROM possible w
  JOIN thing t ON t.kind = 'quarter'
  JOIN range r ON r.world = w.world AND r.subject = t.id AND r.property = 'receipt'
  WHERE w.case_id = 'N1' AND w.stage = :stage)
SELECT 'N1.3', world,
       'highest quarter',
       group_concat(label, ' or ') FILTER (WHERE NOT EXISTS (
         SELECT 1 FROM receipt o WHERE o.world = r.world AND o.low > coalesce(r.high, 9e99))),
       json_group_array(json(claims))
FROM (SELECT * FROM receipt ORDER BY world, subject) r
GROUP BY world;
