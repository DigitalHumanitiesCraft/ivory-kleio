-- question: P6.1
INSERT INTO result (question, world, item, value, claims)
SELECT 'P6.1', w.world, p.id,
       coalesce(group_concat(t.label || ', ' || l.label, '; '), 'nothing known'),
       json_group_array(json(coalesce(k.claims, '[]')))
FROM possible w
JOIN predicate p ON p.family = 'sameness'
LEFT JOIN (known k
  JOIN thing t ON t.id = k.subject
  JOIN range b ON b.world = k.world AND b.subject = t.id AND b.property = 'begin' AND b.high <= 1560
  JOIN range e ON e.world = k.world AND e.subject = t.id AND e.property = 'end' AND e.low >= 1560
  JOIN known s ON s.world = k.world AND s.subject = t.id AND s.predicate = 'stands at'
  JOIN thing l ON l.id = s.object)
  ON k.world = w.world AND k.predicate = p.id AND k.object = 'P6.chapel' AND k.truth = 1
WHERE w.case_id = 'P6' AND w.stage = :stage
GROUP BY w.world, p.id;

-- question: P6.2
INSERT INTO result (question, world, item, value, claims)
SELECT 'P6.2', w.world, t.label || ' owes the wax', v.value, v.claims
FROM possible w
JOIN thing t ON t.id IN ('P6.hospital', 'P6.weigh')
JOIN verdict v ON v.world = w.world AND v.subject = t.id AND v.predicate = 'owes' AND v.object = 'P6.wax'
WHERE w.case_id = 'P6' AND w.stage = :stage
UNION ALL
SELECT 'P6.2', w.world, 'holder of the hospital chapel', coalesce(k.object, 'unknown'), coalesce(k.claims, '[]')
FROM possible w
LEFT JOIN known k ON k.world = w.world AND k.subject = 'P6.hospital' AND k.predicate = 'holder' AND k.truth = 1
WHERE w.case_id = 'P6' AND w.stage = :stage;

-- question: P6.3
INSERT INTO result (question, world, item, value, claims)
SELECT 'P6.3', w.world, 'masonry of 1350 in the weigh house', v.value, v.claims
FROM possible w
JOIN verdict v ON v.world = w.world AND v.subject = 'P6.weigh' AND v.predicate = 'shares masonry' AND v.object = 'P6.chapel'
WHERE w.case_id = 'P6' AND w.stage = :stage
UNION ALL
SELECT 'P6.3', w.world, c.label, s.status, json_array(c.id)
FROM possible w
JOIN claim c ON c.id IN ('P6.R2', 'P6.R3', 'P6.R4', 'P6.R5')
JOIN claim_status s ON s.run = w.run AND s.claim = c.id
WHERE w.case_id = 'P6' AND w.stage = :stage;

-- question: P6.4
INSERT INTO result (question, world, item, value, claims)
SELECT 'P6.4', w.world, p.id, CASE v.value WHEN 'yes' THEN 'right' WHEN 'no' THEN 'wrong' ELSE v.value END, v.claims
FROM possible w
JOIN predicate p ON p.family = 'sameness'
JOIN verdict v ON v.world = w.world AND v.subject = 'P6.weigh' AND v.predicate = p.id AND v.object = 'P6.chapel'
WHERE w.case_id = 'P6' AND w.stage = :stage
UNION ALL
SELECT 'P6.4', w.world, 'was said in 1588', CASE WHEN y.source IS NULL THEN 'unknown' ELSE 'yes' END, json_array('P6.R6', y.source)
FROM possible w
LEFT JOIN testimony y ON y.world = w.world AND y.subject = 'P6.weigh' AND y.predicate = 'is' AND y.object = 'P6.chapel'
WHERE w.case_id = 'P6' AND w.stage = :stage;

-- question: P6.5
-- Successive uses of the plot; in the first count a use is a new building only if it
-- shares no part above ground with an earlier use.
INSERT INTO result (question, world, item, value, claims)
WITH use AS (
  SELECT w.world, s.subject AS house, b.low AS begun, json_array(json(s.claims), json(b.claims), json(e.claims)) AS claims
  FROM possible w
  JOIN known s ON s.world = w.world AND s.predicate = 'stands at' AND s.object = 'P6.gate' AND s.truth = 1
  JOIN range b ON b.world = w.world AND b.subject = s.subject AND b.property = 'begin' AND b.high >= 1350
  JOIN range e ON e.world = w.world AND e.subject = s.subject AND e.property = 'end'
  WHERE w.case_id = 'P6' AND w.stage = :stage AND b.low <= 1588),
shared AS (
  SELECT u.world, u.house, json_group_array(json_array(json(x.claims), json(y.claims), json(a.claims))) AS claims
  FROM use u
  JOIN use v ON v.world = u.world AND v.begun < u.begun
  JOIN known x ON x.world = u.world AND x.subject = u.house AND x.predicate = 'has part' AND x.truth = 1
  JOIN known y ON y.world = u.world AND y.subject = v.house AND y.predicate = 'has part' AND y.object = x.object AND y.truth = 1
  JOIN known a ON a.world = u.world AND a.subject = x.object AND a.predicate = 'lies' AND a.object = 'P6.above'
  GROUP BY u.world, u.house)
SELECT 'P6.5', u.world, 'every new use is a new building', count(*), json_group_array(json(u.claims))
FROM use u GROUP BY u.world
UNION ALL
SELECT 'P6.5', u.world, 'a new building has new masonry above ground', count(*) FILTER (WHERE s.house IS NULL),
       json_array(json_group_array(json(u.claims)), json_group_array(json(coalesce(s.claims, '[]'))),
                  (SELECT json_group_array(json(k.claims)) FROM known k
                   WHERE k.world = u.world AND k.predicate = 'has part' AND k.subject IN (SELECT house FROM use)))
FROM use u LEFT JOIN shared s ON s.world = u.world AND s.house = u.house
GROUP BY u.world;
