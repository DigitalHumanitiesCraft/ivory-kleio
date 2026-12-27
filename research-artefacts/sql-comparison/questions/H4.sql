-- question: H4.1
-- An argument for a value is independent if it does not rest on another claim to the same value.
INSERT INTO result (question, world, item, value, claims)
WITH argument AS (
  SELECT w.world, r.claim, EXISTS (
      SELECT 1 FROM rests_on p JOIN restriction s ON s.claim = p.premise JOIN term u ON u.restriction = s.id
      WHERE p.world = w.world AND p.claim = r.claim AND p.premise <> r.claim
        AND u.quantity = t.quantity AND s.low = r.low AND s.high = r.high) AS repeats
  FROM possible w
  JOIN holds h ON h.world = w.world
  JOIN restriction r ON r.claim = h.claim AND r.low = 1468 AND r.high = 1468
  JOIN term t ON t.restriction = r.id AND t.quantity = 'H4.A.written'
  WHERE w.case_id = 'H4' AND w.stage = :stage)
SELECT 'H4.1', w.world, 'independent arguments for 1468', count(a.claim), json_group_array(a.claim)
FROM possible w LEFT JOIN argument a ON a.world = w.world AND NOT a.repeats
WHERE w.case_id = 'H4' AND w.stage = :stage GROUP BY w.world
UNION ALL
SELECT 'H4.1', a.world, CASE WHEN a.repeats THEN 'rests on another statement of 1468' ELSE 'independent argument' END,
       c.label, json_array(a.claim)
FROM argument a JOIN claim c ON c.id = a.claim
UNION ALL
SELECT 'H4.1', a.world, 'assumption behind it', c.label, json_array(c.id)
FROM argument a JOIN rests_on p ON p.world = a.world AND p.claim = a.claim
JOIN claim c ON c.id = p.premise AND c.kind = 'assumption'
WHERE NOT a.repeats;

-- question: H4.2
INSERT INTO result (question, world, item, value, claims)
SELECT 'H4.2', w.world, t.label || ' written', coalesce('about ' || k.object, r.text), coalesce(k.claims, r.claims)
FROM possible w
JOIN range r ON r.world = w.world AND r.property = 'written'
JOIN thing t ON t.id = r.subject
LEFT JOIN known k ON k.world = w.world AND k.subject = t.id AND k.predicate = 'written about'
WHERE w.case_id = 'H4' AND w.stage = :stage
UNION ALL
SELECT 'H4.2', w.world, 'A and B by one hand', v.value, v.claims
FROM possible w
JOIN verdict v ON v.world = w.world AND v.subject = 'H4.A' AND v.predicate = 'same hand' AND v.object = 'H4.B'
WHERE w.case_id = 'H4' AND w.stage = :stage;

-- question: H4.3
INSERT INTO result (question, world, item, value, claims)
SELECT 'H4.3', w.world, 'shown that A is not from 1468',
  CASE WHEN EXISTS (SELECT 1 FROM possible v JOIN range s ON s.world = v.world AND s.quantity = r.quantity
                    WHERE v.run = w.run AND coalesce(s.low, 1468) <= 1468 AND coalesce(s.high, 1468) >= 1468)
       THEN 'no, 1468 remains possible' ELSE 'yes' END, r.claims
FROM possible w JOIN range r ON r.world = w.world AND r.quantity = 'H4.A.written'
WHERE w.case_id = 'H4' AND w.stage = :stage
UNION ALL
SELECT 'H4.3', w.world, c.label, s.status, json_array(c.id)
FROM possible w
JOIN claim c ON c.id IN ('H4.R2', 'H4.R3')
JOIN claim_status s ON s.run = w.run AND s.claim = c.id
WHERE w.case_id = 'H4' AND w.stage = :stage;
