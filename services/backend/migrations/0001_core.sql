CREATE TABLE roles (id uuid PRIMARY KEY, name text NOT NULL UNIQUE CHECK (name IN ('ADMIN','MANAGER','STAFF')));
INSERT INTO roles VALUES (gen_random_uuid(),'ADMIN'),(gen_random_uuid(),'MANAGER'),(gen_random_uuid(),'STAFF');
CREATE TABLE users (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), username text NOT NULL UNIQUE CHECK (length(username) BETWEEN 3 AND 64),
 display_name text NOT NULL CHECK (length(display_name) BETWEEN 1 AND 160), password_hash text NOT NULL,
 active boolean NOT NULL DEFAULT true, created_at timestamptz NOT NULL DEFAULT now(), updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE user_roles (user_id uuid PRIMARY KEY REFERENCES users(id), role_id uuid NOT NULL REFERENCES roles(id));
CREATE TABLE warehouses (id uuid PRIMARY KEY DEFAULT gen_random_uuid(),code text NOT NULL UNIQUE CHECK (length(code) BETWEEN 1 AND 40),name text NOT NULL CHECK (length(name) BETWEEN 1 AND 160),address text NOT NULL DEFAULT '',active boolean NOT NULL DEFAULT true,created_at timestamptz NOT NULL DEFAULT now(),updated_at timestamptz NOT NULL DEFAULT now());
CREATE TABLE user_warehouses (user_id uuid REFERENCES users(id),warehouse_id uuid REFERENCES warehouses(id),PRIMARY KEY(user_id,warehouse_id));
CREATE TABLE categories (id uuid PRIMARY KEY DEFAULT gen_random_uuid(),code text NOT NULL UNIQUE CHECK (length(code) BETWEEN 1 AND 40),name text NOT NULL CHECK (length(name) BETWEEN 1 AND 160),active boolean NOT NULL DEFAULT true,created_at timestamptz NOT NULL DEFAULT now(),updated_at timestamptz NOT NULL DEFAULT now());
CREATE TABLE suppliers (id uuid PRIMARY KEY DEFAULT gen_random_uuid(),code text NOT NULL UNIQUE CHECK (length(code) BETWEEN 1 AND 40),name text NOT NULL CHECK (length(name) BETWEEN 1 AND 160),contact text NOT NULL DEFAULT '',active boolean NOT NULL DEFAULT true,created_at timestamptz NOT NULL DEFAULT now(),updated_at timestamptz NOT NULL DEFAULT now());
CREATE TABLE products (id uuid PRIMARY KEY DEFAULT gen_random_uuid(),sku text NOT NULL UNIQUE CHECK (length(sku) BETWEEN 1 AND 64),name text NOT NULL CHECK (length(name) BETWEEN 1 AND 200),category_id uuid NOT NULL REFERENCES categories(id),purchase_price numeric(24,6) NOT NULL CHECK (purchase_price>=0),active boolean NOT NULL DEFAULT true,created_at timestamptz NOT NULL DEFAULT now(),updated_at timestamptz NOT NULL DEFAULT now());
CREATE INDEX products_category ON products(category_id);
CREATE TABLE inventory (
 warehouse_id uuid REFERENCES warehouses(id),product_id uuid REFERENCES products(id),quantity bigint NOT NULL DEFAULT 0 CHECK (quantity>=0),average_cost numeric(24,6) NOT NULL DEFAULT 0 CHECK (average_cost>=0),
 minimum_stock bigint NOT NULL DEFAULT 0 CHECK (minimum_stock>=0),target_stock bigint NOT NULL DEFAULT 0,maximum_stock bigint NOT NULL DEFAULT 0,
 updated_at timestamptz NOT NULL DEFAULT now(),PRIMARY KEY(warehouse_id,product_id),CHECK(minimum_stock<=target_stock AND target_stock<=maximum_stock)
);
CREATE TABLE stock_transactions (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(),code text NOT NULL UNIQUE,warehouse_id uuid NOT NULL REFERENCES warehouses(id),supplier_id uuid REFERENCES suppliers(id),kind text NOT NULL CHECK(kind IN ('IN','OUT')),
 status text NOT NULL DEFAULT 'DRAFT' CHECK(status IN ('DRAFT','PENDING','POSTED','CANCELLED')),notes text NOT NULL DEFAULT '' CHECK(length(notes)<=2000),
 created_by uuid NOT NULL REFERENCES users(id),posted_by uuid REFERENCES users(id),created_at timestamptz NOT NULL DEFAULT now(),occurred_at timestamptz NOT NULL DEFAULT now(),posted_at timestamptz,updated_at timestamptz NOT NULL DEFAULT now(),CHECK ((status='POSTED')=(posted_at IS NOT NULL))
);
CREATE INDEX transaction_scope_date ON stock_transactions(warehouse_id,occurred_at DESC);
CREATE INDEX transaction_status ON stock_transactions(status);
CREATE TABLE stock_transaction_items (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(),transaction_id uuid NOT NULL REFERENCES stock_transactions(id),product_id uuid NOT NULL REFERENCES products(id),quantity bigint NOT NULL CHECK(quantity BETWEEN 1 AND 1000000000),unit_cost numeric(24,6) NOT NULL CHECK(unit_cost>=0),posted_unit_cost numeric(24,6) CHECK(posted_unit_cost>=0),UNIQUE(transaction_id,product_id)
);
CREATE INDEX items_product ON stock_transaction_items(product_id);
CREATE TABLE stock_movements (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(),transaction_id uuid NOT NULL REFERENCES stock_transactions(id),item_id uuid NOT NULL UNIQUE REFERENCES stock_transaction_items(id),warehouse_id uuid NOT NULL REFERENCES warehouses(id),product_id uuid NOT NULL REFERENCES products(id),quantity_delta bigint NOT NULL CHECK(quantity_delta<>0),unit_cost numeric(24,6) NOT NULL CHECK(unit_cost>=0),balance_after bigint NOT NULL CHECK(balance_after>=0),occurred_at timestamptz NOT NULL,created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX movement_scope_date ON stock_movements(warehouse_id,occurred_at,product_id);
CREATE TABLE audit_logs (id uuid PRIMARY KEY DEFAULT gen_random_uuid(),actor_id uuid NOT NULL REFERENCES users(id),warehouse_id uuid REFERENCES warehouses(id),action text NOT NULL,entity_type text NOT NULL,entity_id uuid NOT NULL,details jsonb NOT NULL DEFAULT '{}',created_at timestamptz NOT NULL DEFAULT now());
CREATE INDEX audit_scope_date ON audit_logs(warehouse_id,created_at DESC);
CREATE TABLE sessions (token_hash text PRIMARY KEY,user_id uuid NOT NULL REFERENCES users(id),expires_at timestamptz NOT NULL,created_at timestamptz NOT NULL DEFAULT now());
CREATE INDEX sessions_user ON sessions(user_id);
CREATE TABLE ai_conversations (id uuid PRIMARY KEY DEFAULT gen_random_uuid(),user_id uuid NOT NULL REFERENCES users(id),warehouse_id uuid REFERENCES warehouses(id),created_at timestamptz NOT NULL DEFAULT now());
CREATE TABLE ai_messages (id uuid PRIMARY KEY DEFAULT gen_random_uuid(),conversation_id uuid NOT NULL REFERENCES ai_conversations(id),role text NOT NULL CHECK(role IN ('user','assistant')),content text NOT NULL,metadata jsonb NOT NULL DEFAULT '{}',created_at timestamptz NOT NULL DEFAULT now());
CREATE TABLE seed_history (name text PRIMARY KEY,created_at timestamptz NOT NULL DEFAULT now());

CREATE FUNCTION immutable_history() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'IMMUTABLE_HISTORY'; END $$;
CREATE TRIGGER movement_immutable BEFORE UPDATE OR DELETE ON stock_movements FOR EACH ROW EXECUTE FUNCTION immutable_history();
CREATE TRIGGER audit_immutable BEFORE UPDATE OR DELETE ON audit_logs FOR EACH ROW EXECUTE FUNCTION immutable_history();
CREATE FUNCTION protect_document() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
 IF OLD.status IN ('POSTED','CANCELLED') THEN RAISE EXCEPTION 'IMMUTABLE_DOCUMENT'; END IF;
 IF NEW.status<>OLD.status AND NOT ((OLD.status='DRAFT' AND NEW.status IN ('PENDING','CANCELLED')) OR (OLD.status='PENDING' AND NEW.status IN ('POSTED','CANCELLED'))) THEN RAISE EXCEPTION 'INVALID_TRANSITION'; END IF;
 RETURN NEW;
END $$;
CREATE TRIGGER document_guard BEFORE UPDATE ON stock_transactions FOR EACH ROW EXECUTE FUNCTION protect_document();

CREATE FUNCTION post_stock(document_id uuid, actor uuid) RETURNS uuid LANGUAGE plpgsql AS $$
DECLARE doc stock_transactions; line record; current_stock inventory; cost numeric(24,6); new_qty bigint;
BEGIN
 SELECT * INTO doc FROM stock_transactions WHERE id=document_id FOR UPDATE;
 IF NOT FOUND THEN RAISE EXCEPTION 'DOCUMENT_NOT_FOUND'; END IF;
 IF doc.status='POSTED' THEN RETURN doc.id; END IF;
 IF doc.status<>'PENDING' THEN RAISE EXCEPTION 'INVALID_TRANSITION'; END IF;
 IF NOT EXISTS (SELECT 1 FROM warehouses WHERE id=doc.warehouse_id AND active) THEN RAISE EXCEPTION 'INACTIVE_WAREHOUSE'; END IF;
 IF NOT EXISTS (SELECT 1 FROM stock_transaction_items WHERE transaction_id=doc.id) THEN RAISE EXCEPTION 'EMPTY_DOCUMENT'; END IF;
 IF doc.supplier_id IS NOT NULL AND NOT EXISTS(SELECT 1 FROM suppliers WHERE id=doc.supplier_id AND active) THEN RAISE EXCEPTION 'INACTIVE_SUPPLIER'; END IF;
 FOR line IN SELECT i.* FROM stock_transaction_items i WHERE transaction_id=doc.id ORDER BY product_id LOOP
  PERFORM 1 FROM products WHERE id=line.product_id AND active FOR SHARE;
  IF NOT FOUND THEN RAISE EXCEPTION 'INACTIVE_PRODUCT'; END IF;
  INSERT INTO inventory(warehouse_id,product_id) VALUES(doc.warehouse_id,line.product_id) ON CONFLICT DO NOTHING;
  SELECT * INTO current_stock FROM inventory WHERE warehouse_id=doc.warehouse_id AND product_id=line.product_id FOR UPDATE;
  IF doc.kind='OUT' AND current_stock.quantity<line.quantity THEN RAISE EXCEPTION 'INSUFFICIENT_STOCK'; END IF;
  IF doc.kind='IN' THEN
   new_qty:=current_stock.quantity+line.quantity;
   cost:=round((current_stock.quantity*current_stock.average_cost+line.quantity*line.unit_cost)/new_qty,6);
   UPDATE inventory SET quantity=new_qty,average_cost=cost,updated_at=now() WHERE warehouse_id=doc.warehouse_id AND product_id=line.product_id;
   cost:=line.unit_cost;
  ELSE
   new_qty:=current_stock.quantity-line.quantity; cost:=current_stock.average_cost;
   UPDATE inventory SET quantity=new_qty,updated_at=now() WHERE warehouse_id=doc.warehouse_id AND product_id=line.product_id;
  END IF;
  UPDATE stock_transaction_items SET posted_unit_cost=cost WHERE id=line.id;
  INSERT INTO stock_movements(transaction_id,item_id,warehouse_id,product_id,quantity_delta,unit_cost,balance_after,occurred_at)
   VALUES(doc.id,line.id,doc.warehouse_id,line.product_id,CASE WHEN doc.kind='IN' THEN line.quantity ELSE -line.quantity END,cost,new_qty,doc.occurred_at);
 END LOOP;
 UPDATE stock_transactions SET status='POSTED',posted_by=actor,posted_at=now(),updated_at=now() WHERE id=doc.id;
 INSERT INTO audit_logs(actor_id,warehouse_id,action,entity_type,entity_id) VALUES(actor,doc.warehouse_id,'POST','transaction',doc.id);
 RETURN doc.id;
END $$;

GRANT USAGE ON SCHEMA public TO ai_ims_runtime;
GRANT SELECT,INSERT,UPDATE,DELETE ON ALL TABLES IN SCHEMA public TO ai_ims_runtime;
REVOKE UPDATE,DELETE ON stock_movements,audit_logs FROM ai_ims_runtime;
REVOKE ALL ON _sqlx_migrations FROM ai_ims_runtime;
REVOKE CREATE ON SCHEMA public FROM PUBLIC;
REVOKE ALL ON FUNCTION post_stock(uuid,uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION post_stock(uuid,uuid) TO ai_ims_runtime;
