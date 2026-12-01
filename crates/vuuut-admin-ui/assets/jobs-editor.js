/* Tools → Jobs: the job and company editors' own script.
 *
 * The Koenig canvas, the search preview and "Unsaved changes" come from
 * ecom-editor.js. What is here:
 *  - the remote-region field shows only for remote and hybrid jobs;
 *  - "How to apply" shows only the fields the chosen way needs (an email
 *    address, a page address, or the screening questions);
 *  - a company's logo can be uploaded into its field, with a preview.
 * Without it every field is shown and the form still saves; the server
 * rebuilds and re-checks everything.
 */
(function () {
  'use strict';
  function ready(fn) { if (document.readyState !== 'loading') { fn(); } else { document.addEventListener('DOMContentLoaded', fn); } }
  function basePath() { var m = location.pathname.match(/^(.*?)\/(ghost|vuuut)\//); return m ? m[1] : ''; }

  ready(function () {
    var job = document.getElementById('jb-job');
    if (job) {
      var follow = function (name, prefix) {
        function sync() {
          var on = job.querySelector('[name=' + name + ']:checked');
          job.className = job.className.replace(new RegExp('\\b' + prefix + '\\S+', 'g'), '').trim();
          if (on) { job.classList.add(prefix + on.value); }
        }
        job.querySelectorAll('[name=' + name + ']').forEach(function (r) { r.addEventListener('change', sync); });
        sync();
      };
      follow('workplace', 'jb-wp-');
      follow('apply_method', 'jb-apply-');
      job.classList.add('jb-scripted');
    }

    // The pipeline board: choosing a stage moves the candidate at once.
    document.querySelectorAll('[data-autosubmit]').forEach(function (sel) {
      sel.addEventListener('change', function () { if (sel.form.requestSubmit) { sel.form.requestSubmit(); } else { sel.form.submit(); } });
    });

    // Logo upload into a field, with its preview.
    document.querySelectorAll('[data-logo-upload]').forEach(function (label) {
      var input = label.querySelector('input[type=file]');
      var target = document.getElementById(label.getAttribute('data-logo-upload'));
      var preview = document.getElementById(label.getAttribute('data-preview'));
      if (!input || !target) { return; }
      input.addEventListener('change', function () {
        var f = input.files && input.files[0];
        if (!f) { return; }
        label.classList.add('is-busy');
        var data = new FormData();
        data.append('file', f, f.name);
        data.append('purpose', 'image');
        fetch(basePath() + '/ghost/api/admin/images/upload/', { method: 'POST', body: data, credentials: 'same-origin' })
          .then(function (r) { if (!r.ok) { throw new Error('upload'); } return r.json(); })
          .then(function (b) {
            var list = Array.isArray(b) ? b : (b && b.images);
            var u = list && list[0] && list[0].url;
            if (!u) { throw new Error('upload'); }
            target.value = u;
            target.dispatchEvent(new Event('input', { bubbles: true }));
            if (preview) {
              preview.textContent = '';
              var img = document.createElement('img');
              img.src = u;
              img.alt = '';
              preview.appendChild(img);
            }
          })
          .catch(function () { alert('That image could not be uploaded.'); })
          .then(function () { label.classList.remove('is-busy'); input.value = ''; });
      });
    });
  });
})();
