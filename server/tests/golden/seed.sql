INSERT INTO users (id,name,role,pin_hash) VALUES ('u0','Pemilik','pemilik','x'),('u1','Sari','kasir','x'),('u2','Budi','kasir','x');
INSERT INTO customers (id,name,phone) VALUES ('c1','Bu Ani','0811'),('c2','Pak Joko','0822');
INSERT INTO suppliers (id,name,phone,bank) VALUES ('s1','CV Sumber','0833','BCA 123');
INSERT INTO products (id,name,price,cost,category,stock) VALUES
 ('p1','Kopi',5000,3000,'Minuman',50),('p2','Roti',3000,1500,'Makanan',50),('p3','Sabun',4000,2000,'',50),
 ('p5','Beras 5kg',60000,50000,'Sembako',20);
INSERT INTO products (id,name,price,cost,category,deleted) VALUES ('p4','Teh lama',2000,1000,'Minuman',1);

-- Transaksi kasir (dalam periode)
INSERT INTO transactions (id,kind,module,customer_id,description,amount,method,paid,created_at,number,user_id,tax,rounding,fees,service,category) VALUES
 ('t1','masuk','kasir',NULL,'Penjualan',16500,'tunai',1,'2026-12-02 09:10:00','A1-0001','u1',500,0,'',0,''),
 ('t2','masuk','kasir',NULL,'Penjualan',10000,'tunai',1,'2026-12-02 14:30:00','A1-0002','u2',0,0,'',0,''),
 ('t3','masuk','kasir',NULL,'Penjualan',8000,'qris',1,'2026-12-05 19:45:00','B2-0001','u2',0,-50,'[{"name":"Ongkir","amount":2000}]',300,''),
 ('t4','masuk','kasir','c1','Penjualan',12000,'utang',0,'2026-12-06 11:05:00','A1-0003','u1',0,0,'',0,''),
 ('t5','masuk','kasir',NULL,'Penjualan batal',5000,'tunai',1,'2026-12-06 12:00:00','A1-0004','u1',0,0,'',0,''),
 ('t6','keluar','kasir',NULL,'Retur',3000,'tunai',1,'2026-12-07 10:00:00','A1-0005','u1',0,0,'',0,''),
 ('t7','masuk','kasir','c2','Penjualan saldo',2000,'tunai',1,'2026-12-08 16:20:00','A1-0006','u1',0,0,'',0,''),
 ('t21','masuk','kasir',NULL,'Penjualan 31',6000,'tunai',1,'2026-12-31 23:59:59','A1-0007','u1',0,0,'',0,''),
 ('t22','masuk','kasir',NULL,'Penjualan 1 Jan',9999,'tunai',1,'2027-01-01 00:00:00','A1-0008','u1',0,0,'',0,''),
 ('t23','masuk','kasir','c1','Piutang lama',7000,'utang',0,'2026-10-01 10:00:00','A1-0009','u1',0,0,'',0,''),
 ('t24','masuk','kasir',NULL,'Penjualan November',20000,'tunai',1,'2026-11-10 10:00:00','A1-0010','u1',1000,0,'',0,''),
 ('t25','masuk','kasir',NULL,'Penjualan November 2',10000,'qris',1,'2026-11-20 20:00:00','A1-0011','u2',0,0,'',0,'');
UPDATE transactions SET voided_at='2026-12-06 12:30:00' WHERE id='t5';
INSERT INTO sale_items (id,transaction_id,product_id,name,qty,price,cost,discount,factor) VALUES
 ('i1','t1','p1','Kopi',2,5000,3000,0,1),('i2','t1','p2','Roti',2,3000,1500,0,1),
 ('i3','t2','p1','Kopi',2,5000,3000,0,1),
 ('i4','t3','p3','Sabun',2,4000,2000,0,1),
 ('i5','t4','p2','Roti',4,3000,1500,0,1),
 ('i6','t5','p1','Kopi',1,5000,3000,0,1),
 ('i7','t7','p4','Teh lama',1,2000,1000,0,1),
 ('i8','t21','p5','Beras 5kg',1,60000,50000,54000,5),
 ('i9','t24','p1','Kopi',4,5000,3000,0,1),
 ('i10','t25','p3','Sabun',2,4000,2000,0,1);
INSERT INTO return_items (id,transaction_id,sale_item_id,product_id,qty,amount,created_at) VALUES ('r1','t6','i2','p2',1,3000,'2026-12-07 10:00:00');
INSERT INTO payments (id,transaction_id,method,amount,account,created_at) VALUES
 ('y1','t1','tunai',10000,'','2026-12-02 09:10:00'),('y2','t1','qris',6500,'BCA','2026-12-02 09:10:00'),
 ('y3','t2','tunai',10000,'','2026-12-02 14:30:00'),
 ('y4','t3','qris',8000,'Dana','2026-12-05 19:45:00'),
 ('y5','t4','tunai',4000,'','2026-12-10 08:00:00'),
 ('y6','t5','tunai',5000,'','2026-12-06 12:00:00'),
 ('y7','t6','tunai',3000,'','2026-12-07 10:00:00'),
 ('y8','t7','saldo',2000,'','2026-12-08 16:20:00'),
 ('y9','t21','tunai',6000,'','2026-12-31 23:59:59'),
 ('y10','t24','tunai',20000,'','2026-11-10 10:00:00'),
 ('y11','t25','qris',10000,'BCA','2026-11-20 20:00:00'),
 ('y12','t23','tunai',2000,'','2026-11-02 10:00:00');
-- Non-kasir
INSERT INTO transactions (id,kind,module,description,amount,method,paid,created_at,number,category) VALUES
 ('t8','masuk','umum','Setoran modal',100000,'tunai',1,'2026-12-01 08:00:00','A1-0020','Modal'),
 ('t9','keluar','umum','Bayar listrik',50000,'tunai',1,'2026-12-03 10:00:00','A1-0021','Listrik & air'),
 ('t10','keluar','umum','Beli plastik',7000,'tunai',1,'2026-12-04 10:00:00','A1-0022',''),
 ('t11','keluar','umum',' beli  Plastik ',3000,'tunai',1,'2026-12-05 10:00:00','A1-0023',''),
 ('t12','keluar','umum','Prive',20000,'tunai',1,'2026-12-06 10:00:00','A1-0024','Prive pemilik'),
 ('t13','masuk','umum','Jual kardus',4000,'tunai',1,'2026-12-07 10:00:00','A1-0025',''),
 ('t14','masuk','laundry','Laundry',15000,'tunai',1,'2026-12-08 10:00:00','A1-0026',''),
 ('t15','masuk','kos','Sewa kos',500000,'transfer',1,'2026-12-09 10:00:00','A1-0027',''),
 ('t16','keluar','kos','Kembali sewa',100000,'transfer',1,'2026-12-09 11:00:00','A1-0028',''),
 ('t17','masuk','booking','Booking',30000,'qris',1,'2026-12-10 10:00:00','A1-0029',''),
 ('t18','keluar','pembelian','Belanja stok',70000,'tunai',0,'2026-12-11 10:00:00','A1-0030',''),
 ('t19','masuk','saldo','Isi saldo',50000,'qris',1,'2026-12-12 10:00:00','A1-0031',''),
 ('t20','masuk','paket','Paket',8000,'tunai',1,'2026-12-13 10:00:00','A1-0032',''),
 ('t26','keluar','umum','Pindah kas ke bank',30000,'tunai',1,'2026-12-14 10:00:00','A1-0033','Pindah kas'),
 ('t27','masuk','umum','Pindah kas masuk',30000,'transfer',1,'2026-12-14 10:00:00','A1-0034','Pindah kas'),
 ('t28','keluar','umum','Bahan baku',12000,'tunai',1,'2026-12-15 09:00:00','A1-0035','Bahan baku'),
 ('t29','keluar','umum','Bahan baku lagi',8000,'tunai',1,'2026-12-16 09:00:00','A1-0036','Bahan baku'),
 ('t30','keluar','umum','Pinjaman cicil',5000,'tunai',1,'2026-12-16 10:00:00','A1-0037','Bayar pinjaman'),
 ('t31','masuk','umum','Pinjaman masuk',40000,'transfer',1,'2026-12-01 09:00:00','A1-0038','Pinjaman');
INSERT INTO payments (id,transaction_id,method,amount,account,created_at) VALUES
 ('z8','t8','tunai',100000,'','2026-12-01 08:00:00'),('z9','t9','tunai',50000,'','2026-12-03 10:00:00'),
 ('z10','t10','tunai',7000,'','2026-12-04 10:00:00'),('z11','t11','tunai',3000,'','2026-12-05 10:00:00'),
 ('z12','t12','tunai',20000,'','2026-12-06 10:00:00'),('z13','t13','tunai',4000,'','2026-12-07 10:00:00'),
 ('z14','t14','tunai',15000,'','2026-12-08 10:00:00'),('z15','t15','transfer',500000,'BCA','2026-12-09 10:00:00'),
 ('z16','t16','transfer',100000,'BCA','2026-12-09 11:00:00'),('z17','t17','qris',30000,'Dana','2026-12-10 10:00:00'),
 ('z18','t18','tunai',20000,'','2026-12-11 10:00:00'),('z19','t19','qris',50000,'Dana','2026-12-12 10:00:00'),
 ('z20','t20','tunai',8000,'','2026-12-13 10:00:00'),('z26','t26','tunai',30000,'','2026-12-14 10:00:00'),
 ('z27','t27','transfer',30000,'BCA','2026-12-14 10:00:00'),('z28','t28','tunai',12000,'','2026-12-15 09:00:00'),
 ('z29','t29','tunai',8000,'','2026-12-16 09:00:00'),('z30','t30','tunai',5000,'','2026-12-16 10:00:00'),
 ('z31','t31','transfer',40000,'BCA','2026-12-01 09:00:00');
INSERT INTO purchases (id,supplier_id,total,transaction_id,note,created_at) VALUES ('pb1','s1',70000,'t18','Stok kopi','2026-12-11 10:00:00');
INSERT INTO purchase_items (id,purchase_id,product_id,qty,cost) VALUES ('pi1','pb1','p1',10,7000);
INSERT INTO stock_moves (id,product_id,qty,kind,note,created_at) VALUES
 ('m1','p1',-2,'keluar','rusak','2026-12-09 09:00:00'),
 ('m2','p2',3,'opname','selisih opname','2026-12-10 09:00:00'),
 ('m3','p4',-1,'keluar','hilang','2026-12-11 09:00:00'),
 ('m4','p3',-1,'opname','selisih','2026-12-12 09:00:00'),
 ('m5','p1',10,'masuk','beli','2026-12-11 10:00:00'),
 ('m6','p1',-1,'keluar','kedaluwarsa','2026-11-15 09:00:00'),
 ('m7','p5',2,'opname','lebih','2026-12-20 09:00:00');
INSERT INTO stock_opnames (id,note,user_id,created_at) VALUES ('o1','akhir bulan','u1','2026-12-10 09:00:00'),('o2','tanpa item','u2','2026-12-11 09:00:00'),('o3','november','u1','2026-11-30 09:00:00');
INSERT INTO opname_items (id,opname_id,product_id,system_qty,counted_qty) VALUES
 ('oi1','o1','p1',10,8),('oi2','o1','p2',5,8),('oi3','o1','p3',4,4),('oi4','o3','p1',5,6);
INSERT INTO assets (id,name,cost,bought,life_months,salvage) VALUES ('a1','Mesin cuci',12000000,'2026-06-01',24,0),('a3','Etalase',3000000,'2026-12-20',12,300000);
INSERT INTO assets (id,name,cost,bought,life_months,salvage,deleted) VALUES ('a2','Dihapus',9999999,'2026-01-01',12,0,1);
INSERT INTO balance_moves (id,customer_id,amount,kind,created_at) VALUES ('b1','c1',50000,'topup','2026-12-12 10:00:00'),('b2','c2',-2000,'pakai','2026-12-08 16:20:00');
INSERT INTO balance_moves (id,customer_id,amount,kind,deleted,created_at) VALUES ('b3','c1',999,'topup',1,'2026-12-12 10:05:00');
INSERT INTO shifts (id,device_code,user_id,opened_at,opening_cash,closed_at,expected_cash,counted_cash,note) VALUES
 ('sh1','A1','u1','2026-12-02 08:00:00',100000,'2026-12-02 17:00:00',148000,147000,'normal'),
 ('sh2','A1','u2','2026-12-06 08:00:00',50000,NULL,NULL,NULL,''),
 ('sh3','A1','u1','2026-12-02 18:00:00',50000,'2026-12-02 23:00:00',NULL,50000,'');
-- Aset tepi: tanggal 31 + 1 bulan, umur pendek, tepat di batas periode.
INSERT INTO assets (id,name,cost,bought,life_months,salvage) VALUES
 ('a4','Rak',1000000,'2026-01-31',1,0),('a5','Kulkas',4500000,'2026-11-15',3,500000),('a6','Meja',777777,'2026-12-31',7,0),
 ('a7','Lama',2400000,'2020-01-01',12,0),('a8','Panjang',9876543,'2025-12-15',60,123456);
-- Transaksi tepi: pelanggan kosong, nota keluar kasir berutang, pembelian tanpa supplier berutang jatuh tempo.
INSERT INTO transactions (id,kind,module,customer_id,description,amount,method,paid,created_at,number,due_date,user_id) VALUES
 ('t40','masuk','kasir',NULL,'Tanpa pelanggan utang',3000,'utang',0,'2026-12-12 10:00:00','A1-0040','',NULL),
 ('t41','keluar','pembelian',NULL,'Beli tanpa supplier',15000,'tunai',0,'2026-10-20 10:00:00','A1-0041','2026-12-01','u1'),
 ('t42','masuk','kasir','c2','Utang Joko',9000,'utang',0,'2026-12-01 08:00:00','A1-0042','','u1'),
 ('t44','keluar','pembelian',NULL,'Beli s1 lunas sebagian',30000,'tunai',0,'2026-12-03 08:00:00','A1-0044','2026-12-20','u1'),
 ('t45','masuk','kasir',NULL,'Penjualan tanpa kasir',2500,'tunai',1,'2026-12-12 21:15:00','A1-0045','',NULL);
INSERT INTO purchases (id,supplier_id,total,transaction_id,created_at) VALUES ('pb2',NULL,15000,'t41','2026-10-20 10:00:00'),('pb3','s1',30000,'t44','2026-12-03 08:00:00');
INSERT INTO payments (id,transaction_id,method,amount,account,created_at) VALUES
 ('w1','t42','tunai',1000,'','2026-12-04 08:00:00'),('w2','t44','transfer',10000,'BCA','2026-12-05 08:00:00'),('w3','t45','tunai',2500,'','2026-12-12 21:15:00');
INSERT INTO sale_items (id,transaction_id,product_id,name,qty,price,cost,discount,factor) VALUES ('i11','t45','p2','Roti',1,2500,1500,0,1),('i12','t42','p5','Beras',3,3000,2000,0,1);
INSERT INTO shifts (id,device_code,user_id,opened_at,opening_cash,closed_at,expected_cash,counted_cash,note) VALUES ('sh4','B2','u2','2026-12-05 08:00:00',20000,'2026-12-05 20:00:00',NULL,NULL,'tanpa hitung');

-- Laundry (laundry_report, laundry_wages). Upah borongan memakai pengaturan di shared_settings.
INSERT INTO settings (key,value) VALUES ('laundry_wash_rate','1000'),('laundry_iron_rate','500');
INSERT INTO shared_settings (id,value) VALUES ('laundry_wash_rate','1000'),('laundry_iron_rate','500');
INSERT INTO laundry_orders (id,customer_id,service,weight_grams,price_per_kg,total,status,due_date,created_at,number,express_fee,ready_at,material_cost,discount) VALUES
 ('lo1','c1','Cuci setrika',3000,7000,21000,'diambil','2026-12-05','2026-12-03 10:00:00','L-0001',0,'2026-12-04 15:00:00',1500,0),
 ('lo2','c2','Cuci kering lipat',5000,6000,30000,'selesai','2026-12-04','2026-12-03 16:00:00','L-0002',3000,'2026-12-06 09:00:00',2500,2000),
 ('lo3','c1','Bed cover',0,0,14000,'dicuci','2099-01-01','2026-12-10 09:00:00','L-0003',0,'',0,0),
 ('lo4','c2','Setrika saja',0,0,9000,'diterima','2020-01-01','2026-12-12 12:00:00','L-0004',0,'',0,500),
 ('lo5','c1','Cuci kering lipat',1000,6000,5000,'diambil','','2026-12-31 23:30:00','L-0005',0,'',0,0),
 ('lo6','c1','Cuci kering lipat',1000,6000,6000,'diambil','','2027-01-01 00:00:00','L-0006',0,'',0,0),
 ('lo7','c2','Cuci kering lipat',2000,6000,12000,'diambil','','2026-11-20 10:00:00','L-0007',0,'',0,0);
INSERT INTO laundry_items (id,order_id,service_id,name,unit,qty,charged_qty,price,subtotal) VALUES
 ('li1','lo1','ls-cuci-setrika','Cuci setrika','kg',3000,3000,7000,21000),
 ('li2','lo2','ls-cuci-kering','Cuci kering lipat','kg',4500,5000,6000,30000),
 ('li3','lo3','ls-bedcover','Bed cover','pcs',1000,1000,14000,14000),
 ('li4','lo4','ls-setrika','Setrika saja','kg',1800,2000,4500,9000),
 ('li5','lo5','ls-cuci-kering','Cuci kering lipat','kg',1000,1000,5000,5000),
 ('li6','lo6','ls-cuci-kering','Cuci kering lipat','kg',1000,1000,6000,6000),
 ('li7','lo7','ls-cuci-kering','Cuci kering lipat','kg',2000,2000,6000,12000);
INSERT INTO laundry_tasks (id,order_id,stage,worker,grams,deleted) VALUES
 ('lt1','lo1','cuci','Sari',3000,0),('lt2','lo1','setrika','Sari',3000,0),('lt3','lo2','cuci','Budi',5000,0),
 ('lt4','lo2','setrika','Sari',4500,0),('lt5','lo4','setrika','Budi',1800,0),('lt6','lo2','cuci','Sari',900,1),
 ('lt7','lo6','cuci','Budi',1000,0),('lt8','lo7','cuci','Sari',2000,0);

-- Kos (kos_report): tagihan, pembayaran sebagian, bayar di muka, tagihan batal, pengembalian sisa sewa, tagihan tambahan.
INSERT INTO rooms (id,number,monthly_price,tenant_id,deleted) VALUES ('r1','1',600000,'c1',0),('r2','2',700000,'c2',0),('r3','10',500000,NULL,0),('r4','3',400000,NULL,1);
INSERT INTO tenancies (id,room_id,tenant_id,start_date,end_date,period_months,price) VALUES
 ('tn1','r1','c1','2026-01-01',NULL,1,600000),('tn2','r2','c2','2026-01-01',NULL,3,2100000),('tn3','r3','c1','2026-06-01','2026-11-30',1,500000);
INSERT INTO transactions (id,kind,module,customer_id,description,amount,method,paid,created_at,number,category,ref_id) VALUES
 ('k1','masuk','kos','c1','Sewa kamar 1 Des',600000,'tunai',1,'2026-12-01 08:00:00','K-0001','','tn1'),
 ('k2','masuk','kos','c2','Sewa kamar 2 Des',700000,'tunai',0,'2026-12-01 08:00:00','K-0002','','tn2'),
 ('k3','masuk','kos','c1','Sewa kamar 10 Nov',500000,'tunai',1,'2026-11-01 08:00:00','K-0003','','tn3'),
 ('k4','masuk','kos','c2','Sewa batal',300000,'tunai',0,'2026-12-01 08:00:00','K-0004','','tn2'),
 ('k5','keluar','kos','c1','Sisa sewa dikembalikan',100000,'tunai',1,'2026-12-04 10:00:00','K-0005','','tn3'),
 ('k6','masuk','kos','c1','Tagihan tambahan listrik',50000,'tunai',1,'2026-12-05 09:00:00','K-0006','Tagihan tambahan kos','tn1'),
 ('k7','masuk','kos','c2','Sewa 3 bulan di muka',2100000,'tunai',1,'2026-11-20 09:00:00','K-0007','','tn2');
UPDATE transactions SET voided_at='2026-12-02 08:00:00' WHERE id='k4';
INSERT INTO rent_bills (id,room_id,tenant_id,tenancy_id,period,amount,rent,due_date,transaction_id,created_at) VALUES
 ('rb1','r1','c1','tn1','2026-12',600000,600000,'2026-12-05','k1','2026-12-01 08:00:00'),
 ('rb2','r2','c2','tn2','2026-12',700000,700000,'2026-12-10','k2','2026-12-01 08:00:00'),
 ('rb3','r3','c1','tn3','2026-11',500000,500000,'2026-11-05','k3','2026-11-01 08:00:00'),
 ('rb4','r2','c2','tn2','2026-11',300000,300000,'2026-12-20','k4','2026-12-01 08:00:00'),
 ('rb5','r2','c2','tn2','2026-10',700000,700000,'2026-12-31','k7','2026-11-20 09:00:00'),
 ('rb6','r1','c1','tn1','2026-11',600000,600000,'2026-12-15','k7','2026-11-20 09:00:00');
INSERT INTO payments (id,transaction_id,method,amount,account,created_at) VALUES
 ('ky1','k1','tunai',600000,'','2026-12-02 08:00:00'),('ky2','k2','tunai',300000,'','2026-12-10 09:00:00'),
 ('ky3','k3','tunai',500000,'','2026-12-03 09:00:00'),('ky4','k6','tunai',50000,'','2026-12-05 09:00:00'),
 ('ky5','k7','tunai',900000,'','2026-11-20 09:00:00'),('ky6','k7','transfer',1200000,'BCA','2026-12-08 09:00:00');

-- Booking (booking_report): kapster dengan komisi, batal vs tidak datang, di luar periode, tanpa kapster.
INSERT INTO booking_resources (id,name,commission_pct) VALUES ('br1','Andi',10),('br2','Budi',0);
INSERT INTO bookings (id,customer_id,service,start_at,duration_min,price,status,no_show,resource_id) VALUES
 ('b1','c1','Potong','2026-12-02 09:00',30,50000,'selesai',0,'br1'),
 ('b2','c2','Potong','2026-12-02 09:30',30,50000,'selesai',0,'br1'),
 ('b3','c1','Creambath','2026-12-03 14:00',60,120000,'selesai',0,'br2'),
 ('b4','c1','Potong','2026-12-04 10:00',30,50000,'batal',0,'br1'),
 ('b5','c2','Potong','2026-12-05 10:00',30,50000,'batal',1,'br1'),
 ('b6','c1','Potong','2026-12-06 11:00',30,50000,'dijadwalkan',0,NULL),
 ('b7','c2','Potong','2026-12-31 23:00',60,80000,'selesai',0,NULL),
 ('b8','c1','Potong','2027-01-01 00:00',30,50000,'selesai',0,'br1'),
 ('b9','c1','Potong','2026-11-30 23:59',30,50000,'selesai',0,'br1');

-- Dasbor dan stok (summary, list_products): diskon nota, stok menipis, jasa tanpa stok.
UPDATE transactions SET discount = 500 WHERE id IN ('t2', 't45');
UPDATE products SET min_stock = 60 WHERE id = 'p3';
UPDATE products SET min_stock = 20 WHERE id = 'p5';
UPDATE products SET stock = 7, min_stock = 10 WHERE id = 'p2';
INSERT INTO products (id,name,price,cost,category,stock,min_stock,track_stock) VALUES ('p6','Jasa potong',20000,0,'Jasa',0,5,0);
