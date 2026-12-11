-- Tools → Notice board: memo dates and deadline wording (see the SQLite twin).
ALTER TABLE notices ADD COLUMN issued_on VARCHAR(10) NOT NULL DEFAULT '';
ALTER TABLE notice_boards ADD COLUMN deadline VARCHAR(16) NOT NULL DEFAULT 'valid';
