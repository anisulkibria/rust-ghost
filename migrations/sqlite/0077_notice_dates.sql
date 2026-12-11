-- ============================================================================
-- 0077_notice_dates.sql — Tools → Notice board: memo dates and deadlines
-- ============================================================================
--
-- notices.issued_on      'YYYY-MM-DD' or '': the date printed on the memo or
--                        gazette, which is often earlier than the day it was
--                        posted (`published_at`). Shown as "Dated".
-- notice_boards.deadline how the board words a notice's expiry date, from
--                        `vuuut_core::notices::DEADLINES`: valid ("Valid
--                        until" / "Expired"), last ("Last date" / "Closed")
--                        or closes ("Closes" / "Closed"). A Tenders or
--                        Recruitment board uses the last two.
ALTER TABLE notices ADD COLUMN issued_on TEXT NOT NULL DEFAULT '';
ALTER TABLE notice_boards ADD COLUMN deadline TEXT NOT NULL DEFAULT 'valid';
