CREATE TRIGGER IF NOT EXISTS prevent_posted_entry_update
BEFORE UPDATE ON journal_entries
WHEN OLD.status = 'POSTED' AND NEW.status != 'REVERSED'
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
