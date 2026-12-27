-- question: E1.1
INSERT INTO result (question, world, item, value, claims)
SELECT 'E1.1', w.world, 'buyer', t.label, k.claims
FROM possible w
JOIN known k ON k.world = w.world AND k.subject = 'E1.sale' AND k.predicate = 'buyer' AND k.truth = 1
JOIN thing t ON t.id = k.object
WHERE w.case_id = 'E1' AND w.stage = :stage
UNION ALL
SELECT 'E1.1', w.world, 'buyer according to ' || c.label, t.label, json_array(y.source)
FROM possible w
JOIN testimony y ON y.world = w.world AND y.subject = 'E1.sale' AND y.predicate = 'buyer'
JOIN claim c ON c.id = y.source
JOIN thing t ON t.id = y.object
WHERE w.case_id = 'E1' AND w.stage = :stage;

-- question: E1.2
INSERT INTO result (question, world, item, value, claims)
SELECT 'E1.2', w.world, 'consent of Adelheit', v.value, v.claims
FROM possible w
JOIN verdict v ON v.world = w.world AND v.subject = 'E1.sale' AND v.predicate = 'consenting' AND v.object = 'E1.adelheit'
WHERE w.case_id = 'E1' AND w.stage = :stage;

-- question: E1.3
INSERT INTO result (question, world, item, value, claims)
WITH named AS (
  SELECT w.world, y.source, t.kind, t.label, i.class, i.claims
  FROM possible w
  JOIN testimony y ON y.world = w.world AND y.source = 'E1.S1' AND y.subject = 'E1.sale' AND y.truth = 1
  JOIN predicate p ON p.id = y.predicate AND p.family = 'role'
  JOIN thing t ON t.id = y.object
  JOIN identity i ON i.world = w.world AND i.thing = t.id
  WHERE w.case_id = 'E1' AND w.stage = :stage)
SELECT 'E1.3', world, 'natural persons', count(DISTINCT class), json_array(source, json_group_array(json(claims)))
FROM named WHERE kind = 'person' GROUP BY world
UNION ALL
SELECT 'E1.3', world, 'role assignments', count(*), json_array(source)
FROM named WHERE kind = 'person' GROUP BY world
UNION ALL
SELECT 'E1.3', world, 'persons with several roles', label || ' (' || count(*) || ')', json_array(source, json_group_array(json(claims)))
FROM named WHERE kind = 'person' GROUP BY world, class HAVING count(*) > 1
UNION ALL
SELECT 'E1.3', world, 'other participants', group_concat(label, ', '), json_array(source)
FROM named WHERE kind <> 'person' GROUP BY world;

-- question: E1.4
INSERT INTO result (question, world, item, value, claims)
SELECT 'E1.4', w.world, r.property, r.text, r.claims
FROM possible w JOIN range r ON r.world = w.world AND r.subject = 'E1.sale'
WHERE w.case_id = 'E1' AND w.stage = :stage
UNION ALL
SELECT 'E1.4', w.world, 'what became of the difference', coalesce(k.object, 'unknown'), coalesce(k.claims, '[]')
FROM possible w
LEFT JOIN known k ON k.world = w.world AND k.subject = 'E1.sale' AND k.predicate = 'remainder settled by'
WHERE w.case_id = 'E1' AND w.stage = :stage;
