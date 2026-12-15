/* CAT 앱 기능: 데이터베이스(.CAT) 가져오기, 알림, 업데이트 확인.
 * 번역 엔진과는 따로 논다. boot.js 가 엔진을 띄운 뒤 CATApp.started() 를 부른다. */
(function () {
  "use strict";
  var T = window.__TAURI__;
  var REPO = "shune1016-create/CAT";
  var info = null;   // app_info 결과

  // ───── 모양 ─────
  var css = document.createElement("style");
  css.textContent = [
    ".cat-toasts{position:fixed;left:50%;bottom:20px;transform:translateX(-50%);display:flex;flex-direction:column;gap:8px;z-index:9999;max-width:min(560px,92vw)}",
    ".cat-toast{background:color-mix(in oklab,var(--base,#2b2b2e) 88%,#000);color:var(--ink,#f2f0f3);border:1px solid var(--line,#555);border-left:4px solid var(--key,#f0457a);border-radius:12px;padding:10px 14px;font-size:14px;box-shadow:0 6px 24px #0006;display:flex;gap:10px;align-items:center}",
    ".cat-toast.bad{border-left-color:var(--err,#ff8f80)}",
    ".cat-toast button{font:inherit;font-size:13px;padding:4px 12px;border-radius:999px;border:1px solid currentColor;background:transparent;color:inherit;cursor:pointer;white-space:nowrap}",
    ".cat-toast .x{border:0;opacity:.6;padding:0 4px}",
    ".cat-link{font:inherit;font-size:inherit;background:none;border:0;padding:0;margin-left:8px;color:var(--key,#f0457a);cursor:pointer;text-decoration:underline;text-underline-offset:2px}",
    ".cat-boot-error{margin:16px;padding:12px 16px;border-radius:12px;background:#5a2020;color:#fff}"
  ].join("\n");
  document.head.appendChild(css);

  var toasts = document.createElement("div");
  toasts.className = "cat-toasts";
  toasts.setAttribute("role", "status");
  document.body.appendChild(toasts);

  function toast(msg, opt) {
    opt = opt || {};
    var t = document.createElement("div");
    t.className = "cat-toast" + (opt.bad ? " bad" : "");
    var span = document.createElement("span");
    span.textContent = msg;
    span.style.flex = "1";
    t.appendChild(span);
    (opt.actions || []).forEach(function (a) {
      var b = document.createElement("button");
      b.type = "button";
      b.textContent = a.label;
      b.addEventListener("click", function () { a.run(t, span); });
      t.appendChild(b);
    });
    var x = document.createElement("button");
    x.type = "button"; x.className = "x"; x.textContent = "✕"; x.setAttribute("aria-label", "닫기");
    x.addEventListener("click", function () { t.remove(); });
    t.appendChild(x);
    toasts.appendChild(t);
    if (!opt.stay) setTimeout(function () { t.remove(); }, opt.bad ? 12000 : 6000);
    return t;
  }

  // ───── 머리 표(spec)에 줄 추가 ─────
  function specRow(label) {
    var dl = document.querySelector("dl.spec");
    if (!dl) return null;
    var dt = document.createElement("dt"), dd = document.createElement("dd");
    dt.textContent = label;
    dl.appendChild(dt); dl.appendChild(dd);
    return dd;
  }
  function linkBtn(label, run) {
    var b = document.createElement("button");
    b.type = "button"; b.className = "cat-link"; b.textContent = label;
    b.addEventListener("click", run);
    return b;
  }

  // ───── 데이터베이스 가져오기 ─────
  var picker = document.createElement("input");
  picker.type = "file";
  picker.accept = ".CAT,.cat";
  picker.hidden = true;
  document.body.appendChild(picker);
  picker.addEventListener("change", function () {
    var f = picker.files && picker.files[0];
    picker.value = "";
    if (!f) return;
    f.arrayBuffer().then(function (buf) {
      return T.core.invoke("install_database", new Uint8Array(buf));
    }).then(function (m) {
      reloadWith([{ok: true, message: f.name + " 적용됨: " + (m.name || m.id) + " " + m.version}]);
    }, function (e) {
      toast(f.name + " 을(를) 적용하지 못했어요. " + e, {bad: true});
    });
  });

  // 알림을 기억해 두고 새로고침 → 새 데이터베이스로 엔진이 다시 뜬 뒤 보여 줌
  function reloadWith(notices) {
    try { sessionStorage.setItem("cat-notices", JSON.stringify(notices)); } catch (e) { /* 무시 */ }
    location.reload();
  }
  function showNotices(list) {
    (list || []).forEach(function (n) { toast(n.message, {bad: !n.ok}); });
  }
  function pullNotices() {
    return T.core.invoke("take_notices").then(function (list) {
      if (list.some(function (n) { return n.ok; })) reloadWith(list);
      else showNotices(list);
    });
  }

  // ───── 업데이트 ─────
  function newer(a, b) {   // a 가 b 보다 높은 버전인가
    var pa = String(a).replace(/^v/, "").split(/\D+/).map(Number), pb = String(b).replace(/^v/, "").split(/\D+/).map(Number);
    for (var i = 0; i < Math.max(pa.length, pb.length); i++) {
      var x = pa[i] || 0, y = pb[i] || 0;
      if (x !== y) return x > y;
    }
    return false;
  }

  function checkDesktop(manual) {
    if (!T.updater) return Promise.resolve();
    return T.updater.check().then(function (up) {
      if (!up) { if (manual) toast("최신 버전이에요 (v" + info.version + ")"); return; }
      toast("새 버전 v" + up.version + " 이 나왔어요." + (up.body ? " " + up.body.split("\n")[0] : ""), {
        stay: true,
        actions: [{label: "지금 업데이트", run: function (t, span) {
          t.querySelectorAll("button").forEach(function (b) { b.disabled = true; });
          var total = 0, got = 0;
          span.textContent = "내려받는 중…";
          up.downloadAndInstall(function (ev) {
            if (ev.event === "Started") total = ev.data.contentLength || 0;
            else if (ev.event === "Progress") {
              got += ev.data.chunkLength;
              if (total) span.textContent = "내려받는 중… " + Math.round(got * 100 / total) + "%";
            } else if (ev.event === "Finished") span.textContent = "설치하는 중… 곧 다시 켜져요";
          }).then(function () {
            return T.process.relaunch();
          }).catch(function (e) {
            span.textContent = "업데이트하지 못했어요: " + e;
          });
        }}]
      });
    }).catch(function (e) {
      if (manual) toast("업데이트를 확인하지 못했어요: " + e, {bad: true});
    });
  }

  // Android: 앱 안에서 바로 설치할 수 없어서 GitHub 릴리스의 .apk 를 내려받게 안내
  function checkAndroid(manual) {
    return fetch("https://api.github.com/repos/" + REPO + "/releases/latest", {headers: {Accept: "application/vnd.github+json"}})
      .then(function (r) { if (!r.ok) throw new Error("HTTP " + r.status); return r.json(); })
      .then(function (rel) {
        var apk = (rel.assets || []).filter(function (a) { return /\.apk$/i.test(a.name); })[0];
        if (!apk || !newer(rel.tag_name, info.version)) { if (manual) toast("최신 버전이에요 (v" + info.version + ")"); return; }
        toast("새 버전 " + rel.tag_name + " 이 나왔어요.", {stay: true, actions: [{label: "내려받기", run: function () {
          T.opener.openUrl(apk.browser_download_url);
        }}]});
      })
      .catch(function (e) { if (manual) toast("업데이트를 확인하지 못했어요: " + e, {bad: true}); });
  }

  function checkUpdate(manual) {
    return info.platform === "android" ? checkAndroid(manual) : checkDesktop(manual);
  }

  // ───── 시작 ─────
  window.CATApp = {
    started: function (core) {
      try { showNotices(JSON.parse(sessionStorage.getItem("cat-notices") || "[]")); } catch (e) { /* 무시 */ }
      try { sessionStorage.removeItem("cat-notices"); } catch (e) { /* 무시 */ }

      T.core.invoke("app_info").then(function (i) {
        info = i;
        var app = specRow("app");
        if (app) {
          app.textContent = "v" + i.version;
          app.appendChild(linkBtn("업데이트 확인", function () { checkUpdate(true); }));
        }
        var dbRow = specRow("database");
        if (dbRow) {
          dbRow.textContent = core.manifest ? core.manifest.version : core.version;
          dbRow.title = (i.databases || []).map(function (d) { return d.id + " " + d.version + " — " + d.source; }).join("\n");
          dbRow.appendChild(linkBtn(".CAT 가져오기", function () { picker.click(); }));
          if (i.platform !== "android") dbRow.appendChild(linkBtn("폴더", function () {
            T.core.invoke("open_database_dir").catch(function (e) { toast("폴더를 열지 못했어요: " + e, {bad: true}); });
          }));
        }
        setTimeout(function () { checkUpdate(false); }, 3000);
      });

      pullNotices();
      // 앱이 켜져 있는 동안 .CAT 를 더블클릭하면 여기로 알림이 옴
      if (T.event) T.event.listen("cat-notice", pullNotices);
    }
  };
})();
