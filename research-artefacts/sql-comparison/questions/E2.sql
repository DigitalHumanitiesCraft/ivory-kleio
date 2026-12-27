-- question: E2.1
INSERT INTO result (question, world, item, value, claims)
SELECT 'E2.1', w.world, 'burnings', r.text, r.claims
FROM possible w JOIN range r ON r.world = w.world AND r.quantity = 'E2.count'
WHERE w.case_id = 'E2' AND w.stage = :stage
UNION ALL
SELECT 'E2.1', w.world, 'burnings described individually', count(DISTINCT i.class),
       json_array(json_group_array(json(k.claims)), json_group_array(json(i.claims)))
FROM possible w
JOIN known k ON k.world = w.world AND k.predicate = 'describes' AND k.truth = 1
JOIN identity i ON i.world = w.world AND i.thing = k.object
WHERE w.case_id = 'E2' AND w.stage = :stage
GROUP BY w.world;

-- question: E2.2
INSERT INTO result (question, world, item, value, claims)
SELECT 'E2.2', w.world, 'day the four men died', d.text, json_array(json(d.claims), json(n.claims))
FROM possible w
JOIN range n ON n.world = w.world AND n.subject = 'E2.in-S1' AND n.property = 'dead'
JOIN range d ON d.world = w.world AND d.subject = n.subject AND d.property = 'day'
WHERE w.case_id = 'E2' AND w.stage = :stage;

-- question: E2.3
INSERT INTO result (question, world, item, value, claims)
SELECT 'E2.3', w.world, 'houses burned in all', r.text, r.claims
FROM possible w JOIN range r ON r.world = w.world AND r.quantity = 'E2.houses'
WHERE w.case_id = 'E2' AND w.stage = :stage
UNION ALL
SELECT 'E2.3', w.world, 'houses burned on ' || d.text, h.text, json_array(json(h.claims), json(d.claims))
FROM possible w
JOIN thing t ON t.kind = 'burning'
JOIN range h ON h.world = w.world AND h.subject = t.id AND h.property = 'houses' AND h.low = h.high
JOIN range d ON d.world = w.world AND d.subject = t.id AND d.property = 'day'
WHERE w.case_id = 'E2' AND w.stage = :stage;

-- question: E2.4
INSERT INTO result (question, world, item, value, claims)
SELECT 'E2.4', w.world, 'burning in which the father died', t.label, k.claims
FROM possible w
JOIN known k ON k.world = w.world AND k.subject = 'E2.in-S4' AND k.predicate = 'same as' AND k.truth = 1
JOIN thing t ON t.id = k.object AND t.kind = 'burning'
WHERE w.case_id = 'E2' AND w.stage = :stage;
