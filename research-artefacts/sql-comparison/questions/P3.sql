-- question: P3.1
INSERT INTO result (question, world, item, value, claims)
SELECT 'P3.1', w.world, 'position', r.text, r.claims
FROM possible w JOIN range r ON r.world = w.world AND r.quantity = 'P3.position'
WHERE w.case_id = 'P3' AND w.stage = :stage;

-- question: P3.2
INSERT INTO result (question, world, item, value, claims)
SELECT 'P3.2', w.world, 'mile and church', m.object || ', ' || c.object, json_array(json(m.claims), json(c.claims))
FROM possible w
JOIN known m ON m.world = w.world AND m.subject = 'P3.letter' AND m.predicate = 'uses unit'
JOIN known c ON c.world = w.world AND c.subject = 'P3.letter' AND c.predicate = 'measures from'
WHERE w.case_id = 'P3' AND w.stage = :stage;

-- question: P3.3
INSERT INTO result (question, world, item, value, claims)
SELECT 'P3.3', w.world, 'mile', m.object, m.claims
FROM possible w
JOIN known m ON m.world = w.world AND m.subject = 'P3.letter' AND m.predicate = 'uses unit'
WHERE w.case_id = 'P3' AND w.stage = :stage;
