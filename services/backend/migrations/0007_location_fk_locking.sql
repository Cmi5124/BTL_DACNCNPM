-- Bin identity is immutable. Quantity/capacity serialization needs NO KEY UPDATE,
-- which remains compatible with the KEY SHARE locks taken by draft-item FKs.
-- FOR UPDATE caused real create-vs-approve lock upgrade cycles at eight users.
-- Keep applied migrations immutable; replace only the four verified lock clauses.
DO $$
DECLARE change record; definition text; replacement text;
BEGIN
 FOR change IN SELECT * FROM (VALUES
  ('public.post_stock(uuid,uuid)',
   'ORDER BY l.id FOR UPDATE OF l;',
   'ORDER BY l.id FOR NO KEY UPDATE OF l;'),
  ('public.post_location_transfer(uuid,uuid)',
   'ORDER BY l.id FOR UPDATE;',
   'ORDER BY l.id FOR NO KEY UPDATE;'),
  ('public.review_location_stocktake(uuid,uuid)',
   'WHERE id=doc.location_id FOR UPDATE;',
   'WHERE id=doc.location_id FOR NO KEY UPDATE;'),
  ('public.validate_location_stock()',
   'WHERE id=NEW.location_id FOR UPDATE;',
   'WHERE id=NEW.location_id FOR NO KEY UPDATE;')
 ) AS changes(signature,old_clause,new_clause)
 LOOP
  SELECT pg_get_functiondef(change.signature::regprocedure) INTO definition;
  IF (length(definition)-length(replace(definition,change.old_clause,'')))<>length(change.old_clause)
   THEN RAISE EXCEPTION 'LOCATION_LOCK_MIGRATION_SOURCE_MISMATCH: %',change.signature; END IF;
  replacement:=replace(definition,change.old_clause,change.new_clause);
  EXECUTE replacement;
 END LOOP;
END $$;
