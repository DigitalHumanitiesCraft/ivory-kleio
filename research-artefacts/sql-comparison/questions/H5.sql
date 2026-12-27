-- question: H5.1
INSERT INTO result (question, world, item, value, claims)
SELECT 'H5.1', w.world, g.label, CASE WHEN count(r.low) > count(r.high) THEN 'unknown, at least ' || printf('%.10g', total(r.low))
            WHEN total(r.low) < total(r.high) THEN printf('%.10g to %.10g', total(r.low), total(r.high))
            ELSE printf('%.10g', total(r.low)) END,
       json_array(json_group_array(json(coalesce(m.claims, '[]'))), json_group_array(json(coalesce(r.claims, '[]'))),
                  (SELECT json_group_array(json(claims)) FROM known WHERE world = w.world AND predicate = 'stands on'))
FROM possible w
JOIN thing g ON g.kind = 'grain'
LEFT JOIN (known e
  JOIN known m ON m.world = e.world AND m.subject = e.subject AND m.predicate = 'means grain'
  JOIN range r ON r.world = e.world AND r.subject = e.subject AND r.property = 'amount')
  ON e.world = w.world AND e.predicate = 'stands on' AND e.object = 'H5.leaves' AND m.object = g.id
WHERE w.case_id = 'H5' AND w.stage = :stage
GROUP BY w.world, g.id;

-- question: H5.2
INSERT INTO result (question, world, item, value, claims)
SELECT 'H5.2', w.world, 'grain of any kind', CASE WHEN count(r.low) > count(r.high) THEN 'unknown, at least ' || printf('%.10g', total(r.low))
            WHEN total(r.low) < total(r.high) THEN printf('%.10g to %.10g', total(r.low), total(r.high))
            ELSE printf('%.10g', total(r.low)) END,
       json_array(json_group_array(json(e.claims)), json_group_array(json(r.claims)))
FROM possible w
JOIN known e ON e.world = w.world AND e.predicate = 'stands on' AND e.object = 'H5.leaves'
JOIN range r ON r.world = w.world AND r.subject = e.subject AND r.property = 'amount'
WHERE w.case_id = 'H5' AND w.stage = :stage
GROUP BY w.world;

-- question: H5.3
-- Entries that record the same delivery count once.
INSERT INTO result (question, world, item, value, claims)
SELECT 'H5.3', world, 'grain delivered', CASE WHEN count(low) > count(high) THEN 'unknown, at least ' || printf('%.10g', total(low))
            WHEN total(low) < total(high) THEN printf('%.10g to %.10g', total(low), total(high))
            ELSE printf('%.10g', total(low)) END, json_group_array(json(claims))
FROM (
  SELECT w.world, max(r.low) AS low, min(r.high) AS high,
         json_array(json_group_array(json(k.claims)), json_group_array(json(i.claims)), json_group_array(json(r.claims))) AS claims
  FROM possible w
  JOIN known k ON k.world = w.world AND k.predicate = 'records'
  JOIN thing d ON d.id = k.object AND d.kind = 'delivery'
  JOIN identity i ON i.world = w.world AND i.thing = d.id
  JOIN range r ON r.world = w.world AND r.subject = k.subject AND r.property = 'amount'
  WHERE w.case_id = 'H5' AND w.stage = :stage
  GROUP BY w.world, i.class)
GROUP BY world;

-- question: H5.4
INSERT INTO result (question, world, item, value, claims)
SELECT 'H5.4', w.world, 'grain asked for in S6', coalesce(t.label, 'unknown'), coalesce(m.claims, '[]')
FROM possible w
LEFT JOIN (known m JOIN thing t ON t.id = m.object)
  ON m.world = w.world AND m.subject = 'H5.entry6' AND m.predicate = 'means grain' AND m.truth = 1
WHERE w.case_id = 'H5' AND w.stage = :stage;
