/**
 * Seher'den gelen geri bildirimi tabloya yazar ve tablo sahibine e-posta gönderir.
 * Google tablosuna bağlı Apps Script'tir; "Web uygulaması" olarak dağıtılır
 * (Şu kullanıcı olarak yürüt: Ben; Erişimi olanlar: Herkes).
 * İzinler dar tutulur: yalnız bu tablo ve e-posta gönderme.
 *
 * @OnlyCurrentDoc
 */

var ALANLAR = [['tur', 20], ['mesaj', 4000], ['iletisim', 200], ['surum', 100], ['kayit', 6000]];
var GUNLUK_SINIR = 200;   // tabloya yazılan
var GUNLUK_POSTA = 30;    // e-postası gönderilen

function doPost(e) {
  var p = (e && e.parameter) || {};
  var d = ALANLAR.map(function (a) { return String(p[a[0]] || '').trim().slice(0, a[1]); });
  if (p.uygulama !== 'seher' || !d[1]) return yanit('GECERSIZ');

  var kilit = LockService.getScriptLock();
  if (!kilit.tryLock(10000)) return yanit('MESGUL');
  try {
    var bugun = Utilities.formatDate(new Date(), 'Europe/Istanbul', 'yyyy-MM-dd');
    var depo = PropertiesService.getScriptProperties();
    var s = (depo.getProperty('sayac') || '').split('|');
    var sayi = s[0] === bugun ? Number(s[1]) : 0;
    if (sayi >= GUNLUK_SINIR) return yanit('DOLU');
    depo.setProperty('sayac', bugun + '|' + (sayi + 1));

    sayfa().appendRow([new Date()].concat(d.map(duzMetin)));
    if (sayi < GUNLUK_POSTA) {
      MailApp.sendEmail({
        to: Session.getEffectiveUser().getEmail(),
        subject: 'Seher: ' + (d[0] || 'Geri bildirim'),
        body: d[1] + '\n\nİletişim: ' + (d[2] || '-') + '\nSürüm: ' + d[3] + (d[4] ? '\n\nKayıt:\n' + d[4] : '')
      });
    }
  } finally {
    kilit.releaseLock();
  }
  return yanit('TAMAM');
}

/** Formül gibi başlayan yazı, tabloda formül olarak çalışmasın. */
function duzMetin(s) {
  return /^[=+\-@\t]/.test(s) ? "'" + s : s;
}

function sayfa() {
  var t = SpreadsheetApp.getActiveSpreadsheet();
  var s = t.getSheetByName('Geri bildirim');
  if (!s) {
    s = t.insertSheet('Geri bildirim', 0);
    s.appendRow(['Zaman', 'Tür', 'Mesaj', 'İletişim', 'Sürüm', 'Kayıt']);
    s.setFrozenRows(1);
  }
  return s;
}

function yanit(m) {
  return ContentService.createTextOutput(m);
}

/** Dağıtmadan önce bir kez elle çalıştırılır: izinleri ister, deneme satırı ve e-postası bırakır. */
function dene() {
  var y = doPost({ parameter: { uygulama: 'seher', tur: 'Deneme', mesaj: 'Kurulum denemesi. Bu satırı silebilirsin.', surum: 'Seher' } });
  Logger.log(y.getContent());
}
