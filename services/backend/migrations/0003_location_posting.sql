-- Preserve the original WAC implementation byte-for-byte under a private name.
ALTER FUNCTION post_stock(uuid,uuid) RENAME TO post_stock_warehouse_v1;
REVOKE ALL ON FUNCTION post_stock_warehouse_v1(uuid,uuid) FROM ai_ims_runtime,PUBLIC;

CREATE FUNCTION location_actor_allowed(actor uuid,warehouse uuid,needs_manager boolean) RETURNS boolean LANGUAGE sql STABLE AS $$
 SELECT EXISTS(SELECT 1 FROM users u JOIN user_roles ur ON ur.user_id=u.id JOIN roles r ON r.id=ur.role_id
 WHERE u.id=actor AND u.active AND (NOT needs_manager OR r.name IN ('ADMIN','MANAGER'))
 AND (r.name='ADMIN' OR EXISTS(SELECT 1 FROM user_warehouses uw WHERE uw.user_id=u.id AND uw.warehouse_id=warehouse)))
$$;
REVOKE ALL ON FUNCTION location_actor_allowed(uuid,uuid,boolean) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION location_actor_allowed(uuid,uuid,boolean) TO ai_ims_runtime;

CREATE FUNCTION post_stock(document_id uuid,actor uuid) RETURNS uuid LANGUAGE plpgsql SECURITY DEFINER SET search_path=pg_catalog,public AS $$
DECLARE doc public.stock_transactions; row record; old_quantity bigint; result uuid;
BEGIN
 SELECT * INTO doc FROM public.stock_transactions WHERE id=document_id FOR UPDATE;
 IF NOT FOUND THEN RAISE EXCEPTION 'DOCUMENT_NOT_FOUND'; END IF;
 IF NOT public.location_actor_allowed(actor,doc.warehouse_id,true) THEN RAISE EXCEPTION 'LOCATION_FORBIDDEN'; END IF;
 IF doc.status='POSTED' THEN RETURN doc.id; END IF;
 IF doc.status<>'PENDING' THEN RAISE EXCEPTION 'INVALID_TRANSITION'; END IF;
 PERFORM 1 FROM public.location_setup WHERE warehouse_id=doc.warehouse_id AND ready FOR SHARE;
 IF NOT FOUND THEN RETURN public.post_stock_warehouse_v1(document_id,actor); END IF;
 -- All stock operations acquire warehouse/SKU locks before bin locks, in UUID order.
 FOR row IN SELECT product_id FROM public.stock_transaction_items WHERE transaction_id=doc.id ORDER BY product_id LOOP
  INSERT INTO public.inventory(warehouse_id,product_id) VALUES(doc.warehouse_id,row.product_id) ON CONFLICT DO NOTHING;
  PERFORM 1 FROM public.inventory WHERE warehouse_id=doc.warehouse_id AND product_id=row.product_id FOR UPDATE;
 END LOOP;
 IF EXISTS(SELECT 1 FROM public.stock_transaction_items i LEFT JOIN public.transaction_item_allocations a ON a.item_id=i.id
  WHERE i.transaction_id=doc.id GROUP BY i.id,i.quantity HAVING coalesce(sum(a.quantity::numeric),0)<>i.quantity)
 THEN RAISE EXCEPTION 'ALLOCATION_SUM_MISMATCH'; END IF;
 IF NOT EXISTS(SELECT 1 FROM public.stock_transaction_items WHERE transaction_id=doc.id) THEN RAISE EXCEPTION 'EMPTY_DOCUMENT'; END IF;
 PERFORM l.id FROM public.warehouse_locations l JOIN public.transaction_item_allocations a ON a.location_id=l.id
 JOIN public.stock_transaction_items i ON i.id=a.item_id WHERE i.transaction_id=doc.id ORDER BY l.id FOR UPDATE OF l;
 FOR row IN SELECT a.*,i.quantity item_quantity FROM public.transaction_item_allocations a JOIN public.stock_transaction_items i ON i.id=a.item_id WHERE i.transaction_id=doc.id ORDER BY a.location_id,a.product_id LOOP
  IF row.warehouse_id<>doc.warehouse_id THEN RAISE EXCEPTION 'ALLOCATION_WAREHOUSE_MISMATCH'; END IF;
  IF NOT EXISTS(SELECT 1 FROM public.warehouse_locations l JOIN public.warehouse_racks r ON r.id=l.rack_id JOIN public.warehouse_aisles a ON a.id=r.aisle_id JOIN public.warehouse_zones z ON z.id=a.zone_id WHERE l.id=row.location_id AND l.active AND r.active AND a.active AND z.active) THEN RAISE EXCEPTION 'INACTIVE_LOCATION'; END IF;
  SELECT quantity INTO old_quantity FROM public.inventory_locations WHERE location_id=row.location_id AND product_id=row.product_id FOR UPDATE;
  IF doc.kind='OUT' AND coalesce(old_quantity,0)<row.quantity THEN RAISE EXCEPTION 'INSUFFICIENT_LOCATION_STOCK'; END IF;
 END LOOP;
 -- Original function retains exact NUMERIC WAC, ledger, posting audit and retry semantics.
 result:=public.post_stock_warehouse_v1(document_id,actor);
 FOR row IN SELECT a.* FROM public.transaction_item_allocations a JOIN public.stock_transaction_items i ON i.id=a.item_id WHERE i.transaction_id=doc.id ORDER BY a.location_id,a.product_id LOOP
  INSERT INTO public.inventory_locations(warehouse_id,location_id,product_id,quantity) VALUES(doc.warehouse_id,row.location_id,row.product_id,0) ON CONFLICT DO NOTHING;
  UPDATE public.inventory_locations SET quantity=quantity+CASE WHEN doc.kind='IN' THEN row.quantity ELSE -row.quantity END WHERE location_id=row.location_id AND product_id=row.product_id RETURNING quantity INTO old_quantity;
  INSERT INTO public.location_movements(warehouse_id,location_id,product_id,quantity_delta,balance_after,reason,transaction_item_id,source_business_at)
   VALUES(doc.warehouse_id,row.location_id,row.product_id,CASE WHEN doc.kind='IN' THEN row.quantity ELSE -row.quantity END,old_quantity,doc.kind,row.item_id,doc.occurred_at);
 END LOOP;
 RETURN result;
END $$;
REVOKE ALL ON FUNCTION post_stock(uuid,uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION post_stock(uuid,uuid) TO ai_ims_runtime;

CREATE FUNCTION post_location_transfer(document_id uuid,actor uuid) RETURNS uuid LANGUAGE plpgsql SECURITY DEFINER SET search_path=pg_catalog,public AS $$
DECLARE doc public.location_transfers; row record; quantity_after bigint;
BEGIN
 SELECT * INTO doc FROM public.location_transfers WHERE id=document_id FOR UPDATE;
 IF NOT FOUND THEN RAISE EXCEPTION 'DOCUMENT_NOT_FOUND'; END IF;
 IF NOT public.location_actor_allowed(actor,doc.warehouse_id,true) THEN RAISE EXCEPTION 'LOCATION_FORBIDDEN'; END IF;
 IF doc.status='POSTED' THEN RETURN doc.id; END IF;
 IF doc.status<>'PENDING' THEN RAISE EXCEPTION 'INVALID_TRANSITION'; END IF;
 IF NOT EXISTS(SELECT 1 FROM public.warehouses WHERE id=doc.warehouse_id AND active) THEN RAISE EXCEPTION 'INACTIVE_WAREHOUSE'; END IF;
 IF NOT EXISTS(SELECT 1 FROM public.location_setup WHERE warehouse_id=doc.warehouse_id AND ready) THEN RAISE EXCEPTION 'LOCATION_SETUP_REQUIRED'; END IF;
 IF NOT EXISTS(SELECT 1 FROM public.location_transfer_items WHERE transfer_id=doc.id) THEN RAISE EXCEPTION 'EMPTY_DOCUMENT'; END IF;
 PERFORM i.product_id FROM public.inventory i WHERE i.warehouse_id=doc.warehouse_id AND i.product_id IN (SELECT product_id FROM public.location_transfer_items WHERE transfer_id=doc.id) ORDER BY i.product_id FOR SHARE;
 PERFORM l.id FROM public.warehouse_locations l WHERE l.id IN (SELECT source_location_id FROM public.location_transfer_items WHERE transfer_id=doc.id UNION SELECT destination_location_id FROM public.location_transfer_items WHERE transfer_id=doc.id) ORDER BY l.id FOR UPDATE;
 IF EXISTS(SELECT 1 FROM public.location_transfer_items i JOIN public.products p ON p.id=i.product_id WHERE i.transfer_id=doc.id AND NOT p.active) THEN RAISE EXCEPTION 'INACTIVE_PRODUCT'; END IF;
 IF EXISTS(SELECT 1 FROM public.location_transfer_items i JOIN public.warehouse_locations l ON l.id=i.source_location_id OR l.id=i.destination_location_id JOIN public.warehouse_racks r ON r.id=l.rack_id JOIN public.warehouse_aisles a ON a.id=r.aisle_id JOIN public.warehouse_zones z ON z.id=a.zone_id WHERE i.transfer_id=doc.id AND (NOT l.active OR NOT r.active OR NOT a.active OR NOT z.active)) THEN RAISE EXCEPTION 'INACTIVE_LOCATION'; END IF;
 -- Subtract all sources first: no row order may borrow incoming stock to fulfill an unavailable source.
 FOR row IN SELECT * FROM public.location_transfer_items WHERE transfer_id=doc.id ORDER BY source_location_id,product_id,id LOOP
  UPDATE public.inventory_locations SET quantity=quantity-row.quantity WHERE location_id=row.source_location_id AND product_id=row.product_id AND quantity>=row.quantity RETURNING quantity INTO quantity_after;
  IF NOT FOUND THEN RAISE EXCEPTION 'INSUFFICIENT_LOCATION_STOCK'; END IF;
  INSERT INTO public.location_movements(warehouse_id,location_id,product_id,quantity_delta,balance_after,reason,transfer_item_id)
   VALUES(doc.warehouse_id,row.source_location_id,row.product_id,-row.quantity,quantity_after,'TRANSFER_OUT',row.id);
 END LOOP;
 FOR row IN SELECT * FROM public.location_transfer_items WHERE transfer_id=doc.id ORDER BY destination_location_id,product_id,id LOOP
  INSERT INTO public.inventory_locations(warehouse_id,location_id,product_id,quantity) VALUES(doc.warehouse_id,row.destination_location_id,row.product_id,0) ON CONFLICT DO NOTHING;
  UPDATE public.inventory_locations SET quantity=quantity+row.quantity WHERE location_id=row.destination_location_id AND product_id=row.product_id RETURNING quantity INTO quantity_after;
  INSERT INTO public.location_movements(warehouse_id,location_id,product_id,quantity_delta,balance_after,reason,transfer_item_id)
   VALUES(doc.warehouse_id,row.destination_location_id,row.product_id,row.quantity,quantity_after,'TRANSFER_IN',row.id);
 END LOOP;
 UPDATE public.location_transfers SET status='POSTED',posted_by=actor,posted_at=now(),updated_at=now() WHERE id=doc.id;
 INSERT INTO public.audit_logs(actor_id,warehouse_id,action,entity_type,entity_id) VALUES(actor,doc.warehouse_id,'POST','location_transfer',doc.id);
 RETURN doc.id;
END $$;
REVOKE ALL ON FUNCTION post_location_transfer(uuid,uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION post_location_transfer(uuid,uuid) TO ai_ims_runtime;

CREATE FUNCTION review_location_stocktake(document_id uuid,actor uuid) RETURNS uuid LANGUAGE plpgsql SECURITY DEFINER SET search_path=pg_catalog,public AS $$
DECLARE doc public.location_stocktakes;
BEGIN
 SELECT * INTO doc FROM public.location_stocktakes WHERE id=document_id FOR UPDATE;
 IF NOT FOUND THEN RAISE EXCEPTION 'DOCUMENT_NOT_FOUND'; END IF;
 IF NOT public.location_actor_allowed(actor,doc.warehouse_id,true) THEN RAISE EXCEPTION 'LOCATION_FORBIDDEN'; END IF;
 IF doc.status='REVIEWED' THEN RETURN doc.id; END IF;
 IF doc.status<>'PENDING' THEN RAISE EXCEPTION 'INVALID_TRANSITION'; END IF;
 PERFORM 1 FROM public.warehouse_locations WHERE id=doc.location_id FOR UPDATE;
 IF EXISTS(SELECT 1 FROM public.location_stocktake_items s LEFT JOIN public.inventory_locations i ON i.location_id=s.location_id AND i.product_id=s.product_id WHERE s.stocktake_id=doc.id AND (s.expected_quantity<>coalesce(i.quantity,0) OR s.expected_version<>coalesce(i.version,0)))
 OR EXISTS(SELECT 1 FROM public.inventory_locations i WHERE i.location_id=doc.location_id AND i.quantity>0 AND NOT EXISTS(SELECT 1 FROM public.location_stocktake_items s WHERE s.stocktake_id=doc.id AND s.product_id=i.product_id)) THEN RAISE EXCEPTION 'STALE_STOCKTAKE'; END IF;
 IF NOT EXISTS(SELECT 1 FROM public.location_stocktake_items WHERE stocktake_id=doc.id) THEN RAISE EXCEPTION 'EMPTY_DOCUMENT'; END IF;
 UPDATE public.location_stocktakes SET status='REVIEWED',reviewed_by=actor,reviewed_at=now() WHERE id=doc.id;
 INSERT INTO public.audit_logs(actor_id,warehouse_id,action,entity_type,entity_id,details) VALUES(actor,doc.warehouse_id,'REVIEW','location_stocktake',doc.id,jsonb_build_object('inventory_adjusted',false));
 RETURN doc.id;
END $$;
REVOKE ALL ON FUNCTION review_location_stocktake(uuid,uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION review_location_stocktake(uuid,uuid) TO ai_ims_runtime;
