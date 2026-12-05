-- SQLTools GUI smoke, executed with the dedicated reader.
SELECT current_user, current_database(),
       (SELECT count(*) FROM products) skus,
       (SELECT count(*) FROM stock_transactions) documents,
       (SELECT count(*) FROM stock_movements) movements;
