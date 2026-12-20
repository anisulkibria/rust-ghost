-- Demo content batch labels: a tool sample's batch is `tool:<key>`, and keys
-- such as `events-university` and `notices-university` are longer than the
-- 20 characters this column allowed, so recording the sample failed and
-- "Remove" left its rows behind.
ALTER TABLE `dummy_batches` MODIFY `label` varchar(100) NOT NULL;
