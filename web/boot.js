/* CAT 앱 시작: .CAT 데이터베이스를 읽어 엔진이 기대하는 <script id="d-..."> 태그를 다시 만들고,
 * 미뤄 둔 엔진 스크립트(type="text/cat-deferred")를 원래 순서대로 실행한다.
 * 브라우저에서 그냥 열면(앱이 아니면) 데이터베이스를 못 읽으므로 안내만 한다. */
(function () {
  "use strict";
  var T = window.__TAURI__;

  function runDeferred() {
    var list = Array.prototype.slice.call(document.querySelectorAll('script[type="text/cat-deferred"]'));
    list.forEach(function (old) {
      var s = document.createElement("script");
      s.textContent = old.textContent;
      old.parentNode.replaceChild(s, old);   // 인라인 스크립트는 붙이는 순간 동기로 실행됨
    });
  }

  function putData(data) {
    Object.keys(data).forEach(function (id) {
      var s = document.getElementById(id) || document.createElement("script");
      s.type = "application/json";
      s.id = id;
      s.textContent = data[id];
      if (!s.parentNode) document.head.appendChild(s);
    });
  }

  function fail(msg) {
    var box = document.createElement("div");
    box.className = "cat-boot-error";
    box.textContent = msg;
    document.body.prepend(box);
  }

  if (!T || !T.core) {
    fail("이 페이지는 CAT 앱 안에서 열어야 해요 (데이터베이스를 읽을 수 없어요).");
    return;
  }

  T.core.invoke("load_core").then(function (db) {
    window.CAT_DB = db.info;
    putData(db.data);
    try { runDeferred(); }
    catch (e) { fail("번역 엔진을 시작하지 못했어요: " + e); console.error(e); }
    if (window.CATApp) window.CATApp.started(db.info);
  }, function (e) {
    fail("데이터베이스를 읽지 못했어요: " + e);
  });
})();
