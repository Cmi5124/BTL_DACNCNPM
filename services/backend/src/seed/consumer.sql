-- Executed only by the guarded consumer seeder, in the same transaction as users.
DO $$ BEGIN
 IF current_database() <> 'ai_ims_test_consumer_47' THEN RAISE EXCEPTION 'Wrong demo database'; END IF;
END $$;
INSERT INTO warehouses(code,name,address) VALUES
 ('WH001','Kho Hà Nội','Long Biên, Hà Nội'),('WH002','Kho Hồ Chí Minh','Thủ Đức, TP.HCM');
INSERT INTO user_warehouses
 SELECT u.id,w.id FROM users u CROSS JOIN warehouses w
 WHERE u.username='admin' OR w.code=CASE WHEN right(u.username,1)='2' THEN 'WH002' ELSE 'WH001' END;
INSERT INTO categories(code,name) VALUES
 ('A','Đồ uống'),('B','Thực phẩm khô'),('C','Chăm sóc cá nhân'),('D','Đồ dùng gia đình');
INSERT INTO suppliers(code,name) VALUES
 ('SUP001','Nước giải khát An Nhiên'),('SUP002','Thực phẩm Đồng Xanh'),
 ('SUP003','Phân phối Mai Anh'),('SUP004','Gia dụng Phúc An');
CREATE TEMP TABLE catalog(n int PRIMARY KEY, title text, price int, units int) ON COMMIT DROP;
INSERT INTO catalog VALUES
 (1,'Nước khoáng 500 ml',4600,2),(2,'Trà đào 450 ml',8500,2),(3,'Cà phê lon 180 ml',11000,1),
 (4,'Nước cam 1 lít',24000,3),(5,'Sữa đậu nành 200 ml',5900,1),(6,'Nước dừa 330 ml',13500,2),
 (7,'Trà xanh 500 ml',8200,2),(8,'Sữa tươi tiệt trùng 1 lít',28500,3),(9,'Nước chanh 350 ml',7900,2),
 (10,'Ca cao hộp 180 ml',6300,1),(11,'Nước có ga 330 ml',7600,2),(12,'Nước tinh khiết 1,5 lít',8000,4),
 (13,'Mì tôm chua cay 75 g',3600,1),(14,'Gạo thơm 2 kg',49000,4),(15,'Bánh quy bơ 200 g',22000,2),
 (16,'Yến mạch 500 g',48500,2),(17,'Hạt điều rang 150 g',42000,1),(18,'Đường mía 1 kg',21500,3),
 (19,'Muối i-ốt 500 g',5700,2),(20,'Phở bò ăn liền 70 g',7200,1),(21,'Bún gạo khô 400 g',18000,2),
 (22,'Bánh gạo 120 g',12800,2),(23,'Ngũ cốc 350 g',39300,2),(24,'Cà phê xay 250 g',51500,2),
 (25,'Dầu gội bồ kết 350 ml',58000,2),(26,'Sữa tắm 500 ml',63500,2),(27,'Bàn chải mềm',12500,1),
 (28,'Kem đánh răng 180 g',29700,1),(29,'Xà phòng 90 g',8700,1),(30,'Khăn giấy ướt 80 tờ',21800,2),
 (31,'Nước rửa tay 250 ml',26000,2),(32,'Dầu xả 300 ml',49200,2),(33,'Sữa rửa mặt 100 ml',54900,1),
 (34,'Bông tẩy trang 100 miếng',21000,1),(35,'Nước súc miệng 500 ml',56900,2),(36,'Khăn mặt cotton',25700,1),
 (37,'Nước rửa chén 750 ml',31000,3),(38,'Bột giặt 1 kg',39500,3),(39,'Nước lau sàn 1 lít',32500,3),
 (40,'Giấy vệ sinh 4 cuộn',26900,4),(41,'Túi rác 3 cuộn',29800,2),(42,'Mút rửa bát 4 miếng',14200,1),
 (43,'Nước xả vải 800 ml',44000,3),(44,'Găng tay cao su',23700,1),(45,'Màng bọc thực phẩm 30 m',22000,1),
 (46,'Giấy bếp 2 cuộn',27900,3),(47,'Chổi quét bụi',35800,4),(48,'Túi đựng thực phẩm 50 chiếc',16500,1);
INSERT INTO products(sku,name,category_id,purchase_price)
 SELECT 'SP'||lpad(n::text,3,'0'),title,c.id,price FROM catalog JOIN categories c ON c.code=chr(65+(n-1)/12);
INSERT INTO product_storage_profiles(product_id,preferred_zone,storage_class,capacity_units_per_item,fragile,demand_group,scenario_version)
 SELECT p.id,c.code,CASE WHEN units=1 THEN 'SMALL' WHEN units<=3 THEN 'MEDIUM' ELSE 'LARGE' END,
 units,false,CASE WHEN n%3=1 THEN 'A' WHEN n%3=2 THEN 'B' ELSE 'C' END,'consumer-47-v1'
 FROM products p JOIN categories c ON c.id=p.category_id JOIN catalog ON title=p.name;

-- Create business history through the regular posting function before physical cutover.
DO $$
DECLARE w record; doc uuid; actor uuid; d int; k text; stamp timestamptz; offset_wh int;
BEGIN
 SELECT id INTO actor FROM users WHERE username='admin';
 FOR w IN SELECT * FROM warehouses ORDER BY code LOOP
  offset_wh:=right(w.code,1)::int;
  FOR d IN 0..30 LOOP
   FOREACH k IN ARRAY ARRAY['IN','OUT'] LOOP
    IF (k='IN' AND d NOT IN (0,8,15,22,29)) OR (k='OUT' AND d=0) THEN CONTINUE; END IF;
    stamp:=((now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date - 31 + d +
      CASE WHEN k='IN' THEN time '08:20' ELSE time '15:10' END) AT TIME ZONE 'Asia/Ho_Chi_Minh';
    INSERT INTO stock_transactions(code,warehouse_id,kind,created_by,occurred_at,notes,status)
      VALUES(k||'-'||w.code||'-'||to_char(stamp AT TIME ZONE 'Asia/Ho_Chi_Minh','YYYYMMDD'),w.id,k,actor,stamp,'Điều phối hàng tiêu dùng','PENDING') RETURNING id INTO doc;
    INSERT INTO stock_transaction_items(transaction_id,product_id,quantity,unit_cost)
      SELECT doc,p.id,CASE WHEN d=0 THEN 65+(n*13+offset_wh*7)%54
               WHEN k='IN' THEN 14+(n*5+d+offset_wh)%15
               ELSE 1+(n*13+d*7+offset_wh*d+n*d)%8 END,CASE WHEN k='IN' THEN price ELSE 0 END
      FROM catalog JOIN products p ON p.name=title
      WHERE k='IN' OR (n+d+offset_wh)%3<>0;
    PERFORM post_stock(doc,actor);
   END LOOP;
  END LOOP;
 END LOOP;
END $$;
UPDATE inventory SET minimum_stock=58,target_stock=105,maximum_stock=130;
INSERT INTO location_setup(warehouse_id,scenario_version,scenario_hash,cutover_at)
 SELECT id,'consumer-47-v1',encode(sha256('consumer-47-v1'::bytea),'hex'),now() FROM warehouses;
INSERT INTO warehouse_zones(warehouse_id,code,name,preferred_category_id)
 SELECT w.id,c.code,c.name,c.id FROM warehouses w CROSS JOIN categories c;
INSERT INTO warehouse_aisles(warehouse_id,zone_id,number)
 SELECT warehouse_id,id,i FROM warehouse_zones CROSS JOIN generate_series(1,2) i;
INSERT INTO warehouse_racks(warehouse_id,aisle_id,number)
 SELECT warehouse_id,id,i FROM warehouse_aisles CROSS JOIN generate_series(1,2) i;
INSERT INTO warehouse_locations(warehouse_id,rack_id,tier,bin,code,maximum_capacity,access_priority)
 SELECT w.id,r.id,t,b,w.code||'-'||z.code||'-0'||a.number||'-R0'||r.number||'-T0'||t||'-B0'||b,
  400,100*a.number+10*r.number+t
 FROM warehouse_racks r JOIN warehouse_aisles a ON a.id=r.aisle_id JOIN warehouse_zones z ON z.id=a.zone_id
 JOIN warehouses w ON w.id=z.warehouse_id CROSS JOIN generate_series(1,3) t CROSS JOIN generate_series(1,3) b;
-- Assign two distinct slots per item, reserving every third slot for future receipts.
WITH slots AS (
 SELECT l.*,z.code zone,row_number() OVER(PARTITION BY l.warehouse_id,z.id ORDER BY l.bin,l.tier,r.number,a.number) seq
 FROM warehouse_locations l JOIN warehouse_racks r ON l.rack_id=r.id JOIN warehouse_aisles a ON a.id=r.aisle_id
 JOIN warehouse_zones z ON z.id=a.zone_id
), assignment AS (
 SELECT i.*,s.id slot,s.seq,sp.capacity_units_per_item units FROM inventory i JOIN products p ON p.id=i.product_id
 JOIN catalog ON title=p.name JOIN product_storage_profiles sp ON sp.product_id=p.id
 JOIN slots s ON s.warehouse_id=i.warehouse_id AND s.zone=sp.preferred_zone
 AND s.seq IN (3*((n-1)%12)+1,3*((n-1)%12)+2)
)
INSERT INTO inventory_locations(warehouse_id,location_id,product_id,quantity)
 SELECT warehouse_id,slot,product_id,CASE WHEN seq%3=1 THEN quantity/2 ELSE quantity-quantity/2 END FROM assignment;
-- Dedicated slots are sized for 100 packs of their assigned product.
UPDATE warehouse_locations l SET maximum_capacity=100*sp.capacity_units_per_item
 FROM inventory_locations i JOIN product_storage_profiles sp ON sp.product_id=i.product_id
 WHERE i.location_id=l.id;
INSERT INTO location_movements(warehouse_id,location_id,product_id,quantity_delta,balance_after,reason,cutover_batch,occurred_at)
 SELECT i.warehouse_id,i.location_id,i.product_id,i.quantity,i.quantity,'OPENING',s.cutover_batch,s.cutover_at
 FROM inventory_locations i JOIN location_setup s USING(warehouse_id) WHERE i.quantity>0;
UPDATE location_setup SET ready=true;
INSERT INTO seed_history(name) VALUES('consumer-47-v1');
SET CONSTRAINTS ALL IMMEDIATE;
