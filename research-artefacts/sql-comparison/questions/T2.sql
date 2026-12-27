-- question: T2.1
INSERT INTO result (question, world, item, value, claims)
SELECT 'T2.1', w.world, 'reading', n.object || ', ' || d.object || ', year ' || y.text,
       json_array(json(n.claims), json(d.claims), json(y.claims))
FROM possible w
JOIN known n ON n.world = w.world AND n.subject = 'T2.gap' AND n.predicate = 'reads'
JOIN known d ON d.world = w.world AND d.subject = 'T2.dd' AND d.predicate = 'stands for'
JOIN range y ON y.world = w.world AND y.quantity = 'T2.statue.year'
WHERE w.case_id = 'T2' AND w.stage = :stage
UNION ALL
SELECT 'T2.1', w.world, 'proposed by', coalesce(group_concat(c.label, ', '), 'nobody'), json_group_array(c.id)
FROM possible w
LEFT JOIN (holds h JOIN claim c ON c.id = h.claim AND c.kind = 'position') ON h.world = w.world
WHERE w.case_id = 'T2' AND w.stage = :stage
GROUP BY w.world;

-- question: T2.2
INSERT INTO result (question, world, item, value, claims)
SELECT 'T2.2', w.world, 'council decree',
       CASE d.object WHEN 'decreto decurionum' THEN 'yes' ELSE 'no' END, d.claims
FROM possible w
JOIN known d ON d.world = w.world AND d.subject = 'T2.dd' AND d.predicate = 'stands for'
WHERE w.case_id = 'T2' AND w.stage = :stage
UNION ALL
SELECT 'T2.2', w.world, 'year if by decree', y.text, json_array(json(d.claims), json(y.claims))
FROM possible w
JOIN known d ON d.world = w.world AND d.subject = 'T2.dd' AND d.predicate = 'stands for'
 AND d.object = 'decreto decurionum'
JOIN range y ON y.world = w.world AND y.quantity = 'T2.statue.year'
WHERE w.case_id = 'T2' AND w.stage = :stage;

-- question: T2.3
-- A letter counts as preserved if a claim that rests on no option states it.
INSERT INTO result (question, world, item, value, claims)
SELECT 'T2.3', w.world, 'reading', n.object || ', ' || d.object || ', year ' || y.text,
       json_array(json(n.claims), json(d.claims), json(y.claims))
FROM possible w
JOIN known n ON n.world = w.world AND n.subject = 'T2.gap' AND n.predicate = 'reads'
JOIN known d ON d.world = w.world AND d.subject = 'T2.dd' AND d.predicate = 'stands for'
JOIN range y ON y.world = w.world AND y.quantity = 'T2.statue.year'
WHERE w.case_id = 'T2' AND w.stage = :stage
UNION ALL
SELECT 'T2.3', world, 'letters', replace(group_concat(shown, ''), '][', ''), json_group_array(json(claims))
FROM (
  SELECT w.world, l.claims,
    CASE WHEN EXISTS (
      SELECT 1 FROM fact f WHERE f.world = w.world AND f.subject = l.subject AND f.predicate = 'letter'
        AND NOT EXISTS (SELECT 1 FROM rests_on r JOIN option o ON o.claim = r.premise
                        WHERE r.world = f.world AND r.claim = f.origin))
    THEN l.object ELSE '[' || l.object || ']' END AS shown
  FROM possible w
  JOIN known l ON l.world = w.world AND l.predicate = 'letter' AND l.subject GLOB 'T2.gap/*'
  WHERE w.case_id = 'T2' AND w.stage = :stage
  ORDER BY w.world, CAST(substr(l.subject, 8) AS INTEGER) DESC)
GROUP BY world
UNION ALL
SELECT 'T2.3', w.world, c.label, s.status, json_array(c.id)
FROM possible w
JOIN claim c ON c.case_id = w.case_id AND c.kind = 'position'
JOIN claim_status s ON s.run = w.run AND s.claim = c.id
WHERE w.case_id = 'T2' AND w.stage = :stage
UNION ALL
SELECT 'T2.3', w.world, c.label || ' part ' || p.label, s.status, json_array(p.id)
FROM possible w
JOIN claim c ON c.case_id = w.case_id AND c.kind = 'position'
JOIN ground g ON g.claim = c.id
JOIN claim p ON p.id = g.premise
JOIN claim_status s ON s.run = w.run AND s.claim = p.id
WHERE w.case_id = 'T2' AND w.stage = :stage;
