/* Tools → User Roles & Permissions: "only show differences" on the Compare
 * table, and moving a candidate's stage-like selects. The page works

 * without it. */
(function () {
  'use strict';
  var box = document.querySelector('[data-pm-only]');
  if (!box) { return; }
  box.addEventListener('change', function () {
    document.querySelectorAll('.pm-table tbody tr').forEach(function (tr) {
      if (tr.classList.contains('pm-group')) { return; }
      tr.hidden = box.checked && !tr.classList.contains('pm-differs') && !tr.querySelector('.pm-level');
    });
  });
})();
