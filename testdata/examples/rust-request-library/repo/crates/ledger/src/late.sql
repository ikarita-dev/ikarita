-- FROM notices is only a comment.
WITH open AS (SELECT * FROM loans WHERE returned_at IS NULL)
SELECT m.name, o.days FROM open o JOIN members m ON m.id = o.member_id
