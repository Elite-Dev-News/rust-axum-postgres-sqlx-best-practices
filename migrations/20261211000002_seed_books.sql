INSERT INTO authors (name) VALUES
  ('George Orwell'), ('Jane Austen'), ('Mary Shelley'),
  ('J.R.R. Tolkien'), ('Octavia Butler');

INSERT INTO books (title, author_id, year, price_cents, stock) VALUES
  ('Nineteen Eighty-Four', 1, 1949, 1299, 12),
  ('Animal Farm',          1, 1945,  899, 30),
  ('Pride and Prejudice',  2, 1813,  999,  7),
  ('Frankenstein',         3, 1818, 1099,  4),
  ('The Hobbit',           4, 1937, 1499, 20),
  ('Kindred',              5, 1979, 1199,  5);
