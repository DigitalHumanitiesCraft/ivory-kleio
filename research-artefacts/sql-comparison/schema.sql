-- General schema for disputed, revisable historical statements (SQLite 3.45).
--
-- Part 1 stores what was written and claimed. Part 2 derives, for one case at one
-- revision, everything that follows under every combination of open alternatives.
-- Part 3 turns the per-combination results of a question into an answer.
--
-- Vocabulary: a claim is anything that can be relied on or given up (a source, a rule,
-- an interpretation, one option of a choice). A world is one combination of options.
-- Lists of claims are JSON arrays, possibly nested, and are flattened where they are read.
-- Identifiers start with the case code and a dot, e.g. 'P3.R1'.

PRAGMA recursive_triggers = ON;

-- Part 1: records

CREATE TABLE stage (
  case_id TEXT NOT NULL,
  stage   INTEGER NOT NULL,
  label   TEXT NOT NULL,
  PRIMARY KEY (case_id, stage)
) WITHOUT ROWID;

CREATE TABLE claim (
  id      TEXT PRIMARY KEY,
  kind    TEXT NOT NULL CHECK (kind IN
          ('source', 'reading', 'rule', 'assumption', 'interpretation', 'position')),
  author  TEXT,
  text    TEXT NOT NULL,
  case_id TEXT GENERATED ALWAYS AS (substr(id, 1, instr(id, '.') - 1)) STORED,
  label   TEXT GENERATED ALWAYS AS (substr(id, instr(id, '.') + 1)) STORED
);
CREATE INDEX claim_case ON claim (case_id);

-- A claim may be made, withdrawn and made again. stage_to is the first stage without it.
CREATE TABLE assertion (
  claim      TEXT NOT NULL REFERENCES claim,
  stage_from INTEGER NOT NULL DEFAULT 0,
  stage_to   INTEGER,
  certainty  TEXT,
  PRIMARY KEY (claim, stage_from)
) WITHOUT ROWID;

-- All premises of one line are needed; one complete line is enough.
CREATE TABLE ground (
  claim   TEXT NOT NULL REFERENCES claim,
  line    INTEGER NOT NULL DEFAULT 1,
  premise TEXT NOT NULL REFERENCES claim,
  PRIMARY KEY (claim, line, premise)
) WITHOUT ROWID;

-- Exactly one option of a choice is right, as long as the closure claim holds.
CREATE TABLE choice (
  id      TEXT PRIMARY KEY,
  closure TEXT REFERENCES claim,
  text    TEXT NOT NULL
);
CREATE TABLE option (
  claim  TEXT PRIMARY KEY REFERENCES claim,
  choice TEXT NOT NULL REFERENCES choice
) WITHOUT ROWID;

CREATE TABLE thing (
  id    TEXT PRIMARY KEY,
  kind  TEXT NOT NULL,
  label TEXT NOT NULL
);

-- functional: at most one object per subject. coexist: both must exist at the same time.
CREATE TABLE predicate (
  id         TEXT PRIMARY KEY,
  functional INTEGER NOT NULL DEFAULT 0,
  coexist    INTEGER NOT NULL DEFAULT 0,
  inverse    TEXT,
  family     TEXT
);

-- mode 'asserts': the claim takes this to be so. mode 'reports': the source says so.
CREATE TABLE statement (
  claim     TEXT NOT NULL REFERENCES claim,
  subject   TEXT NOT NULL,
  predicate TEXT NOT NULL REFERENCES predicate,
  object    TEXT NOT NULL,
  truth     INTEGER NOT NULL DEFAULT 1 CHECK (truth IN (0, 1)),
  mode      TEXT NOT NULL DEFAULT 'asserts' CHECK (mode IN ('asserts', 'reports')),
  PRIMARY KEY (claim, subject, predicate, object, truth, mode)
) WITHOUT ROWID;
CREATE INDEX statement_spo ON statement (predicate, subject, object);

-- x first y and y second z give x result z. Transitivity is chain (p, p, p).
CREATE TABLE chain (
  first  TEXT NOT NULL REFERENCES predicate,
  second TEXT NOT NULL REFERENCES predicate,
  result TEXT NOT NULL REFERENCES predicate,
  claim  TEXT REFERENCES claim
);

-- The claim says that all pairs of this predicate matching the pattern are recorded.
CREATE TABLE closed (
  claim     TEXT NOT NULL REFERENCES claim,
  predicate TEXT NOT NULL REFERENCES predicate,
  subject   TEXT,
  object    TEXT
);

-- 'begin' and 'end' are the properties that bound the existence of a thing.
CREATE TABLE quantity (
  id       TEXT PRIMARY KEY,
  subject  TEXT NOT NULL,
  property TEXT NOT NULL,
  unit     TEXT NOT NULL,
  whole    INTEGER NOT NULL DEFAULT 0,
  case_id  TEXT GENERATED ALWAYS AS (substr(id, 1, instr(id, '.') - 1)) STORED,
  UNIQUE (subject, property)
);

-- low <= sum of coefficient * quantity <= high. Covers values, ranges, sums, order in time.
CREATE TABLE restriction (
  id    INTEGER PRIMARY KEY,
  claim TEXT NOT NULL REFERENCES claim,
  low   REAL,
  high  REAL
);
CREATE INDEX restriction_claim ON restriction (claim);
CREATE TABLE term (
  restriction INTEGER NOT NULL REFERENCES restriction,
  quantity    TEXT NOT NULL REFERENCES quantity,
  coefficient REAL NOT NULL,
  PRIMARY KEY (restriction, quantity)
) WITHOUT ROWID;

-- Entry view: terms is a JSON object {quantity: coefficient}.
CREATE VIEW linear (claim, low, high, terms) AS SELECT claim, low, high, NULL FROM restriction;
CREATE TRIGGER linear_insert INSTEAD OF INSERT ON linear BEGIN
  INSERT INTO restriction (claim, low, high) VALUES (NEW.claim, NEW.low, NEW.high);
  INSERT INTO term
    SELECT (SELECT max(id) FROM restriction), key, value FROM json_each(NEW.terms);
END;

-- A line of grounds that also needs one quantity to lie certainly before another.
CREATE TABLE ground_order (
  claim   TEXT NOT NULL REFERENCES claim,
  line    INTEGER NOT NULL DEFAULT 1,
  earlier TEXT NOT NULL REFERENCES quantity,
  later   TEXT NOT NULL REFERENCES quantity,
  PRIMARY KEY (claim, line, earlier, later)
) WITHOUT ROWID;

-- Julian calendar. Dates in sources are resolved through the reckoning of their book:
-- year n of a book begins on month/day of the calendar year epoch + n. This covers year
-- styles and regnal years. A dating without month means the first day of that year.
CREATE TABLE calendar (
  day     INTEGER PRIMARY KEY,
  date    TEXT NOT NULL UNIQUE,
  year    INTEGER NOT NULL,
  month   INTEGER NOT NULL,
  dom     INTEGER NOT NULL,
  weekday TEXT NOT NULL
);
CREATE TABLE dating (
  claim    TEXT NOT NULL REFERENCES claim,
  quantity TEXT NOT NULL REFERENCES quantity,
  book     TEXT NOT NULL,
  year     INTEGER NOT NULL,
  month    INTEGER,
  dom      INTEGER
);
CREATE TABLE reckoning (
  claim TEXT NOT NULL REFERENCES claim,
  book  TEXT NOT NULL,
  epoch INTEGER NOT NULL DEFAULT 0,
  month INTEGER NOT NULL,
  dom   INTEGER NOT NULL
);

WITH RECURSIVE
  years (y) AS (SELECT 1000 UNION ALL SELECT y + 1 FROM years WHERE y < 1699),
  months (m, n) AS (VALUES (1,31),(2,28),(3,31),(4,30),(5,31),(6,30),
                           (7,31),(8,31),(9,30),(10,31),(11,30),(12,31)),
  days (d) AS (SELECT 1 UNION ALL SELECT d + 1 FROM days WHERE d < 31)
INSERT INTO calendar
SELECT day, printf('%04d-%02d-%02d', y, m, d), y, m, d,
       CASE day % 7 WHEN 0 THEN 'Monday' WHEN 1 THEN 'Tuesday' WHEN 2 THEN 'Wednesday'
                    WHEN 3 THEN 'Thursday' WHEN 4 THEN 'Friday' WHEN 5 THEN 'Saturday'
                    ELSE 'Sunday' END
FROM (SELECT y, m, d,  -- Julian day number of a Julian calendar date
             367 * y - 7 * (y + 5001 + (m - 9) / 7) / 4 + 275 * m / 9 + d + 1729777 AS day
      FROM years, months, days
      WHERE d <= n + (m = 2 AND y % 4 = 0));

INSERT INTO predicate (id, functional, inverse, family) VALUES
  ('same as', 0, 'same as', 'identity'),
  ('reads', 1, NULL, 'text'),
  ('letter', 1, NULL, 'text');
INSERT INTO chain VALUES ('same as', 'same as', 'same as', NULL);

-- A reading of a passage also states its length and its letters, counted from the end,
-- so that a preserved letter or a measured gap can contradict it.
CREATE TRIGGER spell AFTER INSERT ON statement WHEN NEW.predicate = 'reads' BEGIN
  INSERT INTO linear
    SELECT NEW.claim, length(NEW.object), length(NEW.object), json_object(id, 1)
    FROM quantity WHERE subject = NEW.subject AND property = 'length';
  INSERT INTO statement (claim, subject, predicate, object, truth, mode)
    SELECT NEW.claim, NEW.subject || '/' || dom, 'letter', substr(NEW.object, -dom, 1),
           NEW.truth, NEW.mode
    FROM calendar WHERE year = 1000 AND month = 1 AND dom <= length(NEW.object);
END;

-- Part 2: derivation

CREATE TABLE evaluation (
  run     INTEGER PRIMARY KEY,
  case_id TEXT NOT NULL,
  stage   INTEGER NOT NULL,
  settled INTEGER NOT NULL DEFAULT 1,
  UNIQUE (case_id, stage)
);
CREATE TABLE world (
  id      INTEGER PRIMARY KEY,
  run     INTEGER NOT NULL REFERENCES evaluation,
  draft   INTEGER NOT NULL,  -- 1: all options at once, only used to see which are available
  options TEXT NOT NULL,
  alive   INTEGER NOT NULL DEFAULT 1
);
CREATE INDEX world_run ON world (run, draft);
CREATE TABLE world_option (
  world  INTEGER NOT NULL REFERENCES world,
  claim  TEXT NOT NULL,
  choice TEXT NOT NULL,
  rest   TEXT NOT NULL,      -- the other options, to find worlds that differ in one choice
  PRIMARY KEY (world, claim)
) WITHOUT ROWID;
CREATE INDEX world_option_rest ON world_option (choice, rest);

CREATE TABLE holds (
  world INTEGER NOT NULL,
  claim TEXT NOT NULL,
  pass  INTEGER NOT NULL,
  PRIMARY KEY (world, claim)
) WITHOUT ROWID;
CREATE TABLE because (
  world   INTEGER NOT NULL,
  claim   TEXT NOT NULL,
  premise TEXT NOT NULL,
  PRIMARY KEY (world, claim, premise)
) WITHOUT ROWID;
CREATE TABLE fact (
  world     INTEGER NOT NULL,
  subject   TEXT NOT NULL,
  predicate TEXT NOT NULL,
  object    TEXT NOT NULL,
  truth     INTEGER NOT NULL,
  origin    TEXT NOT NULL,   -- the claim that states it, or 'derived'
  claims    TEXT NOT NULL,
  pass      INTEGER NOT NULL,
  PRIMARY KEY (world, predicate, subject, object, truth, origin)
) WITHOUT ROWID;
CREATE TABLE bound (
  world    INTEGER NOT NULL,
  quantity TEXT NOT NULL,
  side     TEXT NOT NULL,    -- 'low' or 'high'
  origin   TEXT NOT NULL,    -- which record gives the bound
  value    REAL NOT NULL,
  claims   TEXT NOT NULL,
  pass     INTEGER NOT NULL,
  PRIMARY KEY (world, quantity, side, origin)
) WITHOUT ROWID;
CREATE TABLE broken (          -- the pass in which the range of a quantity became empty
  world    INTEGER NOT NULL,
  quantity TEXT NOT NULL,
  pass     INTEGER NOT NULL,
  PRIMARY KEY (world, quantity)
) WITHOUT ROWID;
CREATE TABLE conflict (
  id     INTEGER PRIMARY KEY,
  world  INTEGER NOT NULL,
  about  TEXT NOT NULL,
  claims TEXT NOT NULL
);
CREATE INDEX conflict_world ON conflict (world);
CREATE TABLE rests_on (
  world   INTEGER NOT NULL,
  claim   TEXT NOT NULL,
  premise TEXT NOT NULL,
  PRIMARY KEY (world, claim, premise)
) WITHOUT ROWID;

CREATE VIEW asserted AS
SELECT e.run, e.case_id, e.stage, c.id AS claim
FROM evaluation e
JOIN claim c ON c.case_id = e.case_id
JOIN assertion a ON a.claim = c.id
 AND a.stage_from <= e.stage AND (a.stage_to IS NULL OR e.stage < a.stage_to);

-- The tightest bound per quantity and side; of equal ones the one with fewest claims.
CREATE VIEW tight AS
SELECT world, quantity, side, value, claims FROM (
  SELECT *, row_number() OVER (
    PARTITION BY world, quantity, side
    ORDER BY CASE side WHEN 'low' THEN -value ELSE value END, json_array_length(claims), origin
  ) AS rank FROM bound)
WHERE rank = 1;

-- Bounds that may be used for further inference. A quantity whose range has become empty
-- passes its bounds on once more, so that they can meet other reasons, and then falls
-- silent. Otherwise contradictory restrictions would push each other on forever.
CREATE VIEW usable AS
SELECT t.* FROM tight t
WHERE NOT EXISTS (
  SELECT 1 FROM broken b JOIN world w ON w.id = b.world
  WHERE b.world = t.world AND b.quantity = t.quantity
    AND b.pass < (SELECT max(n) - 1 FROM pass p WHERE p.run = w.run AND p.draft = 0));

CREATE VIEW line AS
SELECT claim, line FROM ground
UNION SELECT claim, line FROM ground_order
UNION SELECT id, 0 FROM claim
      WHERE id NOT IN (SELECT claim FROM ground) AND id NOT IN (SELECT claim FROM ground_order);

CREATE VIEW satisfied_line AS
SELECT w.id AS world, w.run, w.draft, a.claim, l.line
FROM world w
JOIN asserted a ON a.run = w.run
JOIN line l ON l.claim = a.claim
WHERE (w.draft
       OR a.claim NOT IN (SELECT claim FROM option)
       OR EXISTS (SELECT 1 FROM world_option o WHERE o.world = w.id AND o.claim = a.claim))
  AND NOT EXISTS (
    SELECT 1 FROM ground g WHERE g.claim = a.claim AND g.line = l.line
      AND NOT EXISTS (SELECT 1 FROM holds h WHERE h.world = w.id AND h.claim = g.premise))
  AND (w.draft OR NOT EXISTS (
    SELECT 1 FROM ground_order g WHERE g.claim = a.claim AND g.line = l.line
      AND NOT coalesce(
        (SELECT min(value) FROM bound b
          WHERE b.world = w.id AND b.quantity = g.earlier AND b.side = 'high')
        < (SELECT max(value) FROM bound b
          WHERE b.world = w.id AND b.quantity = g.later AND b.side = 'low'), 0)));

CREATE VIEW satisfied_premise AS
SELECT s.world, s.run, s.draft, s.claim, g.premise
FROM satisfied_line s JOIN ground g ON g.claim = s.claim AND g.line = s.line
UNION ALL
SELECT s.world, s.run, s.draft, s.claim, c.closure
FROM satisfied_line s JOIN option o ON o.claim = s.claim JOIN choice c ON c.id = o.choice
WHERE c.closure IS NOT NULL
UNION ALL
SELECT s.world, s.run, s.draft, s.claim, j.atom
FROM satisfied_line s
JOIN ground_order g ON g.claim = s.claim AND g.line = s.line
JOIN tight t ON t.world = s.world
 AND ((t.quantity = g.earlier AND t.side = 'high') OR (t.quantity = g.later AND t.side = 'low'))
JOIN json_tree(t.claims) j
WHERE j.atom IS NOT NULL;

-- Facts that follow from other facts: inverses and chains (transitivity included).
CREATE VIEW derived_fact AS
SELECT f.world, f.object AS subject, p.inverse AS predicate, f.subject AS object,
       f.truth, f.claims
FROM fact f JOIN predicate p ON p.id = f.predicate
WHERE p.inverse IS NOT NULL
UNION ALL
SELECT f.world, f.subject, c.result, g.object, 1, json_array(json(f.claims), json(g.claims), c.claim)
FROM chain c
JOIN fact f ON f.predicate = c.first AND f.truth = 1
JOIN fact g ON g.world = f.world AND g.predicate = c.second AND g.subject = f.object AND g.truth = 1
WHERE f.subject <> g.object
  AND (c.claim IS NULL OR EXISTS (SELECT 1 FROM holds h WHERE h.world = f.world AND h.claim = c.claim));

-- Largest and smallest contribution of each term, as far as its quantity is bounded.
CREATE VIEW contribution AS
SELECT b.world, t.restriction, t.quantity, x.extreme, t.coefficient * b.value AS value, b.claims
FROM (SELECT 'max' AS extreme UNION ALL SELECT 'min') x
JOIN term t
JOIN usable b ON b.quantity = t.quantity
 AND b.side = CASE WHEN (t.coefficient > 0) = (x.extreme = 'max') THEN 'high' ELSE 'low' END;

CREATE VIEW implied_bound AS
-- One restriction, solved for one of its quantities with the bounds of all others.
SELECT h.world, t.quantity,
       CASE WHEN (t.coefficient > 0) = (x.extreme = 'max') THEN 'low' ELSE 'high' END AS side,
       'restriction ' || r.id AS origin,
       (CASE x.extreme WHEN 'max' THEN r.low ELSE r.high END - total(c.value)) / t.coefficient AS value,
       json_array(r.claim, json_group_array(json(c.claims))) AS claims
FROM holds h
JOIN restriction r ON r.claim = h.claim
JOIN term t ON t.restriction = r.id
JOIN (SELECT 'max' AS extreme UNION ALL SELECT 'min') x
LEFT JOIN contribution c ON c.world = h.world AND c.restriction = r.id
      AND c.extreme = x.extreme AND c.quantity <> t.quantity
WHERE CASE x.extreme WHEN 'max' THEN r.low ELSE r.high END IS NOT NULL
GROUP BY h.world, r.id, t.quantity, x.extreme
HAVING count(c.quantity) = (SELECT count(*) - 1 FROM term WHERE restriction = r.id)
UNION ALL
-- Things that are the same share their quantities.
SELECT f.world, q.id, t.side, 'same as ' || f.object, t.value, json_array(json(t.claims), json(f.claims))
FROM fact f
JOIN quantity q ON q.subject = f.subject
JOIN quantity p ON p.subject = f.object AND p.property = q.property
JOIN usable t ON t.world = f.world AND t.quantity = p.id
WHERE f.predicate = 'same as' AND f.truth = 1
UNION ALL
-- Dates resolved through the reckoning of their book.
SELECT h.world, d.quantity, s.side, 'dating ' || d.rowid, k.day, json_array(d.claim, r.claim)
FROM holds h
JOIN dating d ON d.claim = h.claim
JOIN reckoning r ON r.book = d.book
JOIN holds i ON i.world = h.world AND i.claim = r.claim
JOIN calendar k ON k.month = coalesce(d.month, r.month) AND k.dom = coalesce(d.dom, r.dom)
 AND k.year = r.epoch + d.year
   + (coalesce(d.month, r.month) * 100 + coalesce(d.dom, r.dom) < r.month * 100 + r.dom)
JOIN (SELECT 'low' AS side UNION ALL SELECT 'high') s;

-- One round of inference. It repeats itself until nothing new follows. The limit only
-- matters for worlds whose restrictions contradict each other in a cycle.
CREATE TABLE pass (
  run   INTEGER NOT NULL,
  draft INTEGER NOT NULL,
  n     INTEGER NOT NULL,
  PRIMARY KEY (run, draft, n)
) WITHOUT ROWID;
CREATE TRIGGER infer AFTER INSERT ON pass BEGIN
  INSERT OR IGNORE INTO because
    SELECT world, claim, premise FROM satisfied_premise WHERE run = NEW.run AND draft = NEW.draft;
  INSERT OR IGNORE INTO holds
    SELECT world, claim, NEW.n FROM satisfied_line WHERE run = NEW.run AND draft = NEW.draft;
  INSERT OR IGNORE INTO fact
    SELECT h.world, s.subject, s.predicate, s.object, s.truth, s.claim, json_array(s.claim), NEW.n
    FROM world w JOIN holds h ON h.world = w.id JOIN statement s ON s.claim = h.claim
    WHERE w.run = NEW.run AND w.draft = 0 AND NEW.draft = 0 AND s.mode = 'asserts';
  INSERT OR IGNORE INTO fact
    SELECT d.world, d.subject, d.predicate, d.object, d.truth, 'derived',
           (SELECT json_group_array(atom) FROM (SELECT DISTINCT atom FROM json_tree(d.claims)
                                                WHERE atom IS NOT NULL ORDER BY atom)), NEW.n
    FROM derived_fact d JOIN world w ON w.id = d.world
    WHERE w.run = NEW.run AND w.draft = 0 AND NEW.draft = 0
      AND NOT EXISTS (SELECT 1 FROM fact f WHERE f.world = d.world AND f.predicate = d.predicate
                      AND f.subject = d.subject AND f.object = d.object AND f.truth = d.truth
                      AND f.origin = 'derived');
  INSERT INTO bound
    SELECT i.world, i.quantity, i.side, i.origin,
           CASE WHEN q.whole AND i.side = 'low' THEN ceil(i.value - 1e-6)
                WHEN q.whole THEN floor(i.value + 1e-6)
                ELSE round(i.value, 6) END,
           (SELECT json_group_array(atom) FROM (SELECT DISTINCT atom FROM json_tree(i.claims)
                                                WHERE atom IS NOT NULL ORDER BY atom)), NEW.n
    FROM implied_bound i JOIN world w ON w.id = i.world JOIN quantity q ON q.id = i.quantity
    WHERE w.run = NEW.run AND w.draft = 0 AND NEW.draft = 0
    ON CONFLICT DO UPDATE SET value = excluded.value, claims = excluded.claims, pass = excluded.pass
    WHERE CASE side WHEN 'low' THEN excluded.value > value + 1e-6 ELSE excluded.value < value - 1e-6 END;
  INSERT OR IGNORE INTO broken
    SELECT a.world, a.quantity, NEW.n
    FROM world w JOIN bound a ON a.world = w.id AND a.side = 'low'
    JOIN bound b ON b.world = a.world AND b.quantity = a.quantity AND b.side = 'high'
    WHERE w.run = NEW.run AND w.draft = 0 AND NEW.draft = 0 AND a.value > b.value + 1e-6;
  UPDATE evaluation SET settled = 0 WHERE run = NEW.run AND NEW.n >= 60;
  INSERT INTO pass
    SELECT NEW.run, NEW.draft, NEW.n + 1
    WHERE NEW.n < 60 AND EXISTS (
      SELECT 1 FROM world w WHERE w.run = NEW.run AND w.draft = NEW.draft AND (
           EXISTS (SELECT 1 FROM holds h WHERE h.world = w.id AND h.pass = NEW.n)
        OR EXISTS (SELECT 1 FROM fact f WHERE f.world = w.id AND f.pass = NEW.n)
        OR EXISTS (SELECT 1 FROM bound b WHERE b.world = w.id AND b.pass = NEW.n)));
END;

-- All combinations of the options that are available, i.e. asserted, with their grounds
-- and with the closure of their choice still standing.
CREATE VIEW combination AS
WITH RECURSIVE
  available AS (
    SELECT w.run, o.choice, o.claim, dense_rank() OVER (PARTITION BY w.run ORDER BY o.choice) AS position
    FROM world w JOIN holds h ON h.world = w.id JOIN option o ON o.claim = h.claim
    JOIN choice c ON c.id = o.choice
    WHERE w.draft AND (c.closure IS NULL OR EXISTS (
      SELECT 1 FROM holds x WHERE x.world = w.id AND x.claim = c.closure))),
  pick (run, position, options) AS (
    SELECT run, 0, '[]' FROM evaluation
    UNION ALL
    SELECT p.run, a.position, json_insert(p.options, '$[#]', a.claim)
    FROM pick p JOIN available a ON a.run = p.run AND a.position = p.position + 1)
SELECT run, options FROM pick p
WHERE position = (SELECT coalesce(max(position), 0) FROM available a WHERE a.run = p.run);

CREATE VIEW contradiction_found AS
SELECT a.world, 'range of ' || a.quantity AS about, json_array(json(a.claims), json(b.claims)) AS claims
FROM bound a JOIN bound b ON b.world = a.world AND b.quantity = a.quantity AND b.side = 'high'
WHERE a.side = 'low' AND a.value > b.value + 1e-6
UNION ALL
SELECT f.world, f.subject || ' ' || f.predicate || ' ' || f.object, json_array(json(f.claims), json(g.claims))
FROM fact f JOIN fact g USING (world, predicate, subject, object)
WHERE f.truth = 1 AND g.truth = 0
UNION ALL
SELECT f.world, f.subject || ' ' || f.predicate, json_array(json(f.claims), json(g.claims))
FROM fact f JOIN predicate p ON p.id = f.predicate AND p.functional
JOIN fact g USING (world, predicate, subject)
WHERE f.truth = 1 AND g.truth = 1 AND f.object < g.object
UNION ALL
SELECT f.world, f.subject || ' ' || f.predicate || ' ' || f.object, json_array(json(f.claims), json(a.claims))
FROM fact f JOIN apart a ON a.world = f.world AND a.x = f.subject AND a.y = f.object
JOIN predicate p ON p.id = f.predicate AND p.coexist
WHERE f.truth = 1;

-- Two things that certainly never existed at the same time.
CREATE VIEW apart AS
WITH later AS (
  SELECT b.world, p.subject AS x, q.subject AS y, json_array(json(b.claims), json(e.claims)) AS claims
  FROM tight b
  JOIN quantity p ON p.id = b.quantity AND p.property = 'begin'
  JOIN tight e ON e.world = b.world AND e.side = 'high'
  JOIN quantity q ON q.id = e.quantity AND q.property = 'end'
  WHERE b.side = 'low' AND b.value > e.value)
SELECT world, x, y, claims FROM later
UNION ALL SELECT world, y, x, claims FROM later;

CREATE VIEW reach AS
WITH RECURSIVE r (world, claim, premise) AS (
  SELECT world, claim, claim FROM holds
  UNION
  SELECT r.world, r.claim, b.premise FROM r JOIN because b ON b.world = r.world AND b.claim = r.premise)
SELECT * FROM r;

-- INSERT INTO evaluation (case_id, stage) derives everything for that revision.
CREATE TRIGGER evaluate AFTER INSERT ON evaluation BEGIN
  INSERT INTO world (run, draft, options) VALUES (NEW.run, 1, '[]');
  INSERT INTO pass VALUES (NEW.run, 1, 1);
  INSERT INTO world (run, draft, options) SELECT run, 0, options FROM combination WHERE run = NEW.run;
  INSERT INTO world_option
    SELECT w.id, j.value, o.choice,
           (SELECT json_group_array(k.value) FROM json_each(w.options) k WHERE k.key <> j.key)
    FROM world w JOIN json_each(w.options) j JOIN option o ON o.claim = j.value
    WHERE w.run = NEW.run AND w.draft = 0;
  INSERT INTO pass VALUES (NEW.run, 0, 1);
  INSERT INTO rests_on
    SELECT r.world, r.claim, r.premise FROM reach r JOIN world w ON w.id = r.world
    WHERE w.run = NEW.run AND w.draft = 0;
  INSERT INTO conflict (world, about, claims)
    SELECT DISTINCT c.world, c.about,
      (SELECT json_group_array(atom) FROM (SELECT DISTINCT atom FROM json_tree(c.claims)
                                           WHERE atom IS NOT NULL ORDER BY atom))
    FROM contradiction_found c JOIN world w ON w.id = c.world WHERE w.run = NEW.run;
  UPDATE world SET alive = 0
    WHERE run = NEW.run AND (draft OR id IN (SELECT world FROM conflict));
END;

-- Part 3: answers

-- Views for questions. A question reads possible worlds, or all worlds where it asks
-- what a source says regardless of contradictions elsewhere.
CREATE VIEW possible AS
SELECT w.id AS world, w.run, e.case_id, e.stage
FROM world w JOIN evaluation e USING (run) WHERE w.alive;
CREATE VIEW any_world AS
SELECT w.id AS world, w.run, e.case_id, e.stage
FROM world w JOIN evaluation e USING (run) WHERE NOT w.draft;

CREATE VIEW range AS
SELECT w.id AS world, q.id AS quantity, q.subject, q.property, q.unit, l.value AS low, h.value AS high,
  json_array(json(coalesce(l.claims, '[]')), json(coalesce(h.claims, '[]'))) AS claims,
  CASE WHEN l.value IS NULL AND h.value IS NULL THEN 'unknown'
       WHEN h.value IS NULL THEN 'unknown, at least ' || l.shown
       WHEN l.value IS NULL THEN 'unknown, at most ' || h.shown
       WHEN l.value = h.value THEN l.shown
       ELSE l.shown || ' to ' || h.shown END AS text
FROM world w JOIN evaluation e USING (run) JOIN quantity q ON q.case_id = e.case_id
LEFT JOIN (SELECT t.*, coalesce(k.date, printf('%.10g', t.value)) AS shown
           FROM tight t JOIN quantity u ON u.id = t.quantity
           LEFT JOIN calendar k ON u.unit = 'day' AND k.day = t.value) l
  ON l.world = w.id AND l.quantity = q.id AND l.side = 'low'
LEFT JOIN (SELECT t.*, coalesce(k.date, printf('%.10g', t.value)) AS shown
           FROM tight t JOIN quantity u ON u.id = t.quantity
           LEFT JOIN calendar k ON u.unit = 'day' AND k.day = t.value) h
  ON h.world = w.id AND h.quantity = q.id AND h.side = 'high'
WHERE NOT w.draft;

-- Facts with the grounds of all claims that state them.
CREATE VIEW known AS
SELECT world, subject, predicate, object, truth, json_group_array(json(claims)) AS claims
FROM fact GROUP BY world, predicate, subject, object, truth;

-- yes, no or unknown for any triple. 'no' needs a ground: a denial, things that never
-- coexisted, a complete list that lacks the pair, or a chain all of whose links fail.
CREATE VIEW simple_verdict AS
SELECT w.id AS world, s.id AS subject, p.id AS predicate, o.id AS object,
  CASE WHEN t.claims IS NOT NULL THEN 'yes'
       WHEN f.claims IS NOT NULL OR a.claims IS NOT NULL OR c.claims IS NOT NULL THEN 'no'
       ELSE 'unknown' END AS value,
  coalesce(t.claims, f.claims, a.claims, c.claims, '[]') AS claims
FROM world w JOIN thing s JOIN predicate p JOIN thing o
LEFT JOIN known t ON t.world = w.id AND t.predicate = p.id AND t.subject = s.id AND t.object = o.id AND t.truth = 1
LEFT JOIN known f ON f.world = w.id AND f.predicate = p.id AND f.subject = s.id AND f.object = o.id AND f.truth = 0
LEFT JOIN (SELECT world, x, y, min(claims) AS claims FROM apart GROUP BY world, x, y) a
  ON p.coexist AND a.world = w.id AND a.x = s.id AND a.y = o.id
LEFT JOIN (SELECT h.world, d.predicate, d.subject, d.object, json_array(d.claim) AS claims
           FROM closed d JOIN holds h ON h.claim = d.claim) c
  ON c.world = w.id AND c.predicate = p.id
 AND (c.subject IS NULL OR c.subject = s.id) AND (c.object IS NULL OR c.object = o.id);

CREATE VIEW verdict AS
SELECT v.world, v.subject, v.predicate, v.object,
  CASE WHEN v.value = 'unknown' AND n.claims IS NOT NULL THEN 'no' ELSE v.value END AS value,
  CASE WHEN v.value = 'unknown' AND n.claims IS NOT NULL THEN n.claims ELSE v.claims END AS claims
FROM simple_verdict v
LEFT JOIN (
  -- The list of first links is complete and every one of them fails to lead on.
  SELECT h.world, d.subject, c.result, z.id AS object,
         json_array(d.claim, c.claim, json_group_array(json(k.claims)), json_group_array(json(s.claims))) AS claims
  FROM closed d
  JOIN holds h ON h.claim = d.claim
  JOIN chain c ON c.first = d.predicate
  JOIN thing z
  JOIN known k ON k.world = h.world AND k.predicate = d.predicate AND k.subject = d.subject AND k.truth = 1
  JOIN simple_verdict s ON s.world = h.world AND s.subject = k.object AND s.predicate = c.second AND s.object = z.id
  WHERE d.subject IS NOT NULL AND d.object IS NULL
  GROUP BY h.world, d.subject, c.result, z.id
  HAVING min(s.value = 'no')) n
  ON n.world = v.world AND n.subject = v.subject AND n.result = v.predicate AND n.object = v.object;

-- One representative per group of things that are the same.
CREATE VIEW identity AS
SELECT w.id AS world, t.id AS thing, min(t.id, coalesce(min(f.object), t.id)) AS class,
       json_group_array(json(coalesce(f.claims, '[]'))) AS claims
FROM world w JOIN thing t
LEFT JOIN fact f ON f.world = w.id AND f.predicate = 'same as' AND f.subject = t.id AND f.truth = 1
GROUP BY w.id, t.id;

-- What a source says, whether or not anyone believes it.
CREATE VIEW testimony AS
SELECT h.world, s.claim AS source, s.subject, s.predicate, s.object, s.truth
FROM holds h JOIN statement s ON s.claim = h.claim AND s.mode = 'reports';

CREATE VIEW claim_status AS
SELECT e.run, e.case_id, e.stage, c.id AS claim,
  CASE WHEN NOT EXISTS (SELECT 1 FROM asserted a WHERE a.run = e.run AND a.claim = c.id)
       THEN CASE WHEN EXISTS (SELECT 1 FROM assertion a WHERE a.claim = c.id AND a.stage_from <= e.stage)
                 THEN 'withdrawn' ELSE 'not yet made' END
       WHEN NOT EXISTS (SELECT 1 FROM world w JOIN holds h ON h.world = w.id
                        WHERE w.run = e.run AND NOT w.draft AND h.claim = c.id) THEN 'without ground'
       WHEN NOT EXISTS (SELECT 1 FROM world w JOIN holds h ON h.world = w.id
                        WHERE w.run = e.run AND w.alive AND h.claim = c.id) THEN 'excluded'
       WHEN EXISTS (SELECT 1 FROM world w WHERE w.run = e.run AND w.alive AND NOT EXISTS (
                      SELECT 1 FROM holds h WHERE h.world = w.id AND h.claim = c.id)) THEN 'possible'
       ELSE 'stands' END AS status
FROM evaluation e JOIN claim c ON c.case_id = e.case_id;

-- A question is an INSERT into this table: one row per world and value. line separates
-- independent reasons for the same value.
CREATE TABLE result (
  question TEXT NOT NULL,
  world    INTEGER NOT NULL,
  item     TEXT NOT NULL,
  value    TEXT NOT NULL,
  claims   TEXT NOT NULL,
  line     TEXT NOT NULL DEFAULT ''
);
CREATE INDEX result_question ON result (question, world, item);

CREATE VIEW asked AS
SELECT DISTINCT r.question, w.run, r.item FROM result r JOIN world w ON w.id = r.world;

CREATE VIEW outcome AS
SELECT a.question, a.run, a.item, w.id AS world, w.alive,
       CASE WHEN w.alive OR EXISTS (SELECT 1 FROM result r WHERE r.question = a.question
                                    AND r.world = w.id AND r.item = a.item)
            THEN (SELECT json_group_array(value) FROM (
                    SELECT DISTINCT r.value FROM result r
                    WHERE r.question = a.question AND r.world = w.id AND r.item = a.item ORDER BY r.value))
            ELSE 'impossible' END AS signature
FROM asked a JOIN world w ON w.run = a.run AND NOT w.draft;

-- A choice matters for an item if changing only this choice can change the outcome.
CREATE VIEW relevant AS
SELECT DISTINCT o.question, o.run, o.item, x.choice
FROM outcome o
JOIN world_option x ON x.world = o.world
JOIN world_option y ON y.choice = x.choice AND y.rest = x.rest AND y.claim <> x.claim
JOIN outcome p ON p.world = y.world AND p.question = o.question AND p.item = o.item AND p.run = o.run
WHERE p.signature <> o.signature;

CREATE VIEW projected AS
SELECT o.question, o.run, o.item, o.world, o.alive,
       (SELECT json_group_array(claim) FROM (
          SELECT x.claim FROM world_option x JOIN relevant v
            ON v.question = o.question AND v.run = o.run AND v.item = o.item AND v.choice = x.choice
          WHERE x.world = o.world ORDER BY x.claim)) AS under
FROM outcome o;

-- Why a combination is impossible, with full grounds. rank 1: the shortest reasons.
CREATE VIEW excluded AS
SELECT question, run, item, under, min(about) AS about, grounds, min(rank) AS rank FROM (
  SELECT p.question, p.run, p.item, p.under, c.about,
         rank() OVER (PARTITION BY p.question, p.run, p.item, p.under
                      ORDER BY json_array_length(c.claims)) AS rank,
         (SELECT json_group_array(premise) FROM (
            SELECT DISTINCT r.premise FROM json_each(c.claims) j
            JOIN rests_on r ON r.world = c.world AND r.claim = j.value ORDER BY r.premise)) AS grounds
  FROM projected p JOIN conflict c ON c.world = p.world
  WHERE NOT p.alive)
GROUP BY question, run, item, under, grounds;

-- The answer: value, the options it depends on, its grounds, and what the exclusion of
-- the other combinations rests on.
CREATE VIEW answer AS
SELECT e.case_id, e.stage, p.question, p.item, r.value, r.line, p.under,
  (SELECT json_group_array(premise) FROM (
     SELECT DISTINCT o.premise
     FROM projected q JOIN result s ON s.question = q.question AND s.world = q.world AND s.item = q.item
     JOIN json_tree(s.claims) j ON j.atom IS NOT NULL
     JOIN rests_on o ON o.world = q.world AND o.claim = j.atom
     WHERE q.question = p.question AND q.run = p.run AND q.item = p.item AND q.under = p.under
       AND s.value = r.value AND s.line = r.line
     ORDER BY o.premise)) AS grounds,
  (SELECT json_group_array(value) FROM (
     SELECT DISTINCT j.value FROM excluded x JOIN json_each(x.grounds) j
     WHERE x.question = p.question AND x.run = p.run AND x.item = p.item AND x.rank = 1
     ORDER BY j.value)) AS by_exclusion
FROM projected p
JOIN evaluation e ON e.run = p.run
JOIN result r ON r.question = p.question AND r.world = p.world AND r.item = p.item
GROUP BY p.question, p.run, p.item, r.value, r.line, p.under;

-- If no world is possible: the reasons that occur in every world, options left aside.
CREATE VIEW contradiction AS
WITH base AS (
  SELECT DISTINCT w.run, c.world, (
    SELECT json_group_array(premise) FROM (
      SELECT DISTINCT r.premise FROM json_each(c.claims) j
      JOIN rests_on r ON r.world = c.world AND r.claim = j.value
      WHERE r.premise NOT IN (SELECT claim FROM option) ORDER BY r.premise)) AS grounds
  FROM conflict c JOIN world w ON w.id = c.world
  WHERE NOT EXISTS (SELECT 1 FROM world a WHERE a.run = w.run AND a.alive))
SELECT e.case_id, e.stage, b.grounds
FROM base b JOIN evaluation e USING (run)
GROUP BY b.run, b.grounds
HAVING count(DISTINCT b.world) = (SELECT count(*) FROM world w WHERE w.run = b.run AND NOT w.draft);
