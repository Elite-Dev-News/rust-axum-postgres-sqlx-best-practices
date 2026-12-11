CREATE TABLE authors (
  id    BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  name  TEXT NOT NULL UNIQUE
);

CREATE TABLE books (
  id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  title       TEXT NOT NULL,
  author_id   BIGINT NOT NULL REFERENCES authors (id),
  year        INT,
  price_cents BIGINT NOT NULL CHECK (price_cents >= 0),
  stock       INT NOT NULL DEFAULT 0 CHECK (stock >= 0),
  CONSTRAINT books_title_author_key UNIQUE (title, author_id)
);

CREATE TABLE orders (
  id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  book_id     BIGINT NOT NULL REFERENCES books (id),
  created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
