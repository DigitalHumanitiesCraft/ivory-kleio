-- question: N3.1
-- What S1 says is read from its own dates, in every world, even if the rest contradicts it.
INSERT INTO result (question, world, item, value, claims)
SELECT 'N3.1', w.world, 'entry S1 written', k.date, b.claims
FROM any_world w
JOIN bound b ON b.world = w.world AND b.quantity = 'N3.entry' AND b.side = 'low' AND b.origin GLOB 'dating *'
JOIN calendar k ON k.day = b.value
WHERE w.case_id = 'N3' AND w.stage = :stage
UNION ALL
SELECT 'N3.1', w.world, 'S1 places the fire', j.date || ' to ' || k.date, json_array(json(a.claims), json(b.claims), 'N3.R3')
FROM any_world w
JOIN bound a ON a.world = w.world AND a.quantity = 'N3.bookyear' AND a.side = 'low' AND a.origin GLOB 'dating *'
JOIN calendar j ON j.day = a.value
JOIN bound b ON b.world = w.world AND b.quantity = 'N3.entry' AND b.side = 'high' AND b.origin GLOB 'dating *'
JOIN calendar k ON k.day = b.value
JOIN holds h ON h.world = w.world AND h.claim = 'N3.R3'
WHERE w.case_id = 'N3' AND w.stage = :stage;

-- question: N3.2
INSERT INTO result (question, world, item, value, claims)
SELECT 'N3.2', w.world, 'fire', r.text, r.claims
FROM possible w JOIN range r ON r.world = w.world AND r.quantity = 'N3.fire'
WHERE w.case_id = 'N3' AND w.stage = :stage;

-- question: N3.3
INSERT INTO result (question, world, item, value, claims)
SELECT 'N3.3', w.world, 'if ' || h.label, c.label, json_array(c.id)
FROM possible w
JOIN world_option x ON x.world = w.world AND x.choice = 'N3.hall'
JOIN claim h ON h.id = x.claim
JOIN world_option y ON y.world = w.world AND y.choice = 'N3.rule'
JOIN claim c ON c.id = y.claim
WHERE w.case_id = 'N3' AND w.stage = :stage;
