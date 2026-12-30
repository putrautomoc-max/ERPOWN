DROP TRIGGER IF EXISTS prevent_posted_entry_update;
DROP TRIGGER IF EXISTS prevent_posted_entry_delete;
DROP TRIGGER IF EXISTS prevent_posted_line_insert;
DROP TRIGGER IF EXISTS prevent_posted_line_update;
DROP TRIGGER IF EXISTS prevent_posted_line_delete;
CREATE TRIGGER IF NOT EXISTS prevent_posted_entry_update
BEFORE UPDATE ON journal_entries
WHEN OLD.status IN ('POSTED','REVERSED') AND NOT (
  OLD.status='POSTED' AND NEW.status='REVERSED'
  AND NEW.company_id=OLD.company_id AND NEW.entry_number=OLD.entry_number
  AND NEW.entry_date=OLD.entry_date AND NEW.memo IS OLD.memo
  AND NEW.reversal_of IS OLD.reversal_of AND NEW.created_at=OLD.created_at
  AND NEW.posted_at IS OLD.posted_at
)
BEGIN SELECT RAISE(ABORT, 'Posted journal entries are immutable; reverse the entry instead.'); END;

CREATE TRIGGER IF NOT EXISTS prevent_posted_entry_delete
BEFORE DELETE ON journal_entries
WHEN OLD.status IN ('POSTED','REVERSED')
BEGIN SELECT RAISE(ABORT, 'Posted or reversed journal entries cannot be deleted.'); END;

CREATE TRIGGER IF NOT EXISTS prevent_posted_line_insert
BEFORE INSERT ON journal_lines
WHEN (SELECT status FROM journal_entries WHERE id=NEW.journal_entry_id) != 'DRAFT'
BEGIN SELECT RAISE(ABORT, 'Journal lines can only be added to draft entries.'); END;

CREATE TRIGGER IF NOT EXISTS prevent_posted_line_update
BEFORE UPDATE ON journal_lines
WHEN (SELECT status FROM journal_entries WHERE id=OLD.journal_entry_id) != 'DRAFT'
BEGIN SELECT RAISE(ABORT, 'Posted journal lines are immutable.'); END;

CREATE TRIGGER IF NOT EXISTS prevent_posted_line_delete
BEFORE DELETE ON journal_lines
WHEN (SELECT status FROM journal_entries WHERE id=OLD.journal_entry_id) != 'DRAFT'
BEGIN SELECT RAISE(ABORT, 'Posted journal lines are immutable.'); END;
