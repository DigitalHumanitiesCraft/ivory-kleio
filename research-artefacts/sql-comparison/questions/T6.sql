-- question: T6.1
INSERT INTO result (question, world, item, value, claims, line)
SELECT 'T6.1', w.world, 'S1 written', r.text, r.claims, ''
FROM possible w JOIN range r ON r.world = w.world AND r.quantity = 'T6.doc1.written'
WHERE w.case_id = 'T6' AND w.stage = :stage
UNION ALL
-- Every bound that excludes the year is a reason of its own.
SELECT 'T6.1', w.world, t.label || ' written in 1083',
       CASE WHEN b.origin IS NOT NULL THEN 'no' WHEN r.low = r.high THEN 'yes' ELSE 'possible' END,
       coalesce(b.claims, r.claims), coalesce(b.origin, '')
FROM possible w
JOIN range r ON r.world = w.world AND r.property = 'written'
JOIN thing t ON t.id = r.subject
LEFT JOIN bound b ON b.world = w.world AND b.quantity = r.quantity
 AND ((b.side = 'low' AND b.value > 1083) OR (b.side = 'high' AND b.value < 1083))
WHERE w.case_id = 'T6' AND w.stage = :stage
UNION ALL
SELECT 'T6.1', w.world, 'year S1 claims for itself', y.object, json_array(y.source), ''
FROM possible w
JOIN testimony y ON y.world = w.world AND y.subject = 'T6.doc1' AND y.predicate = 'dates itself'
WHERE w.case_id = 'T6' AND w.stage = :stage;

-- question: T6.3
INSERT INTO result (question, world, item, value, claims)
SELECT 'T6.3', w.world, g.label,
  CASE WHEN i.claims IS NOT NULL
       THEN 'attested independently by ' || (SELECT label FROM claim WHERE id = i.object)
       ELSE 'stated by ' || group_concat(c.label, ', ') FILTER (WHERE r.object IS NULL)
         || coalesce('; repeated by ' || group_concat(c.label, ', ') FILTER (WHERE r.object IS NOT NULL), '')
         || '; not independently confirmed'
         || CASE WHEN f.claims IS NULL THEN '; not disproved' ELSE '; disproved' END END,
  coalesce(i.claims, json_group_array(y.source))
FROM possible w
JOIN thing g ON g.id IN ('T6.mill', 'T6.gift1083')
JOIN testimony y ON y.world = w.world AND y.subject = g.id AND y.predicate = 'given by'
JOIN claim c ON c.id = y.source
LEFT JOIN known i ON i.world = w.world AND i.subject = g.id AND i.predicate = 'independently attested by'
LEFT JOIN known f ON f.world = w.world AND f.subject = g.id AND f.predicate = 'given by' AND f.truth = 0
LEFT JOIN known r ON r.world = w.world AND r.subject = y.source AND r.predicate = 'repeats'
WHERE w.case_id = 'T6' AND w.stage = :stage
GROUP BY w.world, g.id
UNION ALL
SELECT 'T6.3', w.world, 'year of the gift', r.text, r.claims
FROM possible w JOIN range r ON r.world = w.world AND r.quantity = 'T6.mill.year'
WHERE w.case_id = 'T6' AND w.stage = :stage
UNION ALL
SELECT 'T6.3', w.world, 'S1 as evidence of its content',
       CASE v.value WHEN 'no' THEN 'no value' ELSE 'not refuted' END, v.claims
FROM possible w
JOIN verdict v ON v.world = w.world AND v.subject = 'T6.doc1' AND v.predicate = 'evidence for' AND v.object = 'T6.self'
WHERE w.case_id = 'T6' AND w.stage = :stage;

-- question: T6.4
INSERT INTO result (question, world, item, value, claims)
SELECT 'T6.4', w.world, g.label,
  CASE WHEN i.claims IS NOT NULL
       THEN 'attested independently by ' || (SELECT label FROM claim WHERE id = i.object)
       ELSE 'stated by ' || group_concat(c.label, ', ') FILTER (WHERE r.object IS NULL)
         || coalesce('; repeated by ' || group_concat(c.label, ', ') FILTER (WHERE r.object IS NOT NULL), '')
         || '; not independently confirmed'
         || CASE WHEN f.claims IS NULL THEN '; not disproved' ELSE '; disproved' END END,
  coalesce(i.claims, json_group_array(y.source))
FROM possible w
JOIN thing g ON g.id = 'T6.toll'
JOIN testimony y ON y.world = w.world AND y.subject = g.id AND y.predicate = 'given by'
JOIN claim c ON c.id = y.source
LEFT JOIN known i ON i.world = w.world AND i.subject = g.id AND i.predicate = 'independently attested by'
LEFT JOIN known f ON f.world = w.world AND f.subject = g.id AND f.predicate = 'given by' AND f.truth = 0
LEFT JOIN known r ON r.world = w.world AND r.subject = y.source AND r.predicate = 'repeats'
WHERE w.case_id = 'T6' AND w.stage = :stage
GROUP BY w.world, g.id;

-- question: T6.5
INSERT INTO result (question, world, item, value, claims)
SELECT 'T6.5', w.world, q.item, v.value, v.claims
FROM possible w
JOIN (SELECT 'S3 genuine' AS item, 'T6.doc3' AS s, 'genuine as' AS p, 'T6.self' AS o
      UNION ALL SELECT 'judge saw and repeated S1', 'T6.judge', 'saw', 'T6.doc1'
      UNION ALL SELECT 'what the repeated text says', 'T6.toll', 'given by', 'T6.adalwin') q
JOIN verdict v ON v.world = w.world AND v.subject = q.s AND v.predicate = q.p AND v.object = q.o
WHERE w.case_id = 'T6' AND w.stage = :stage;
