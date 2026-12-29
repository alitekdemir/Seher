# Seher'i GitHub'a gönderir. Klasörde sağ tık > "PowerShell ile çalıştır" ya da:
#   powershell -ExecutionPolicy Bypass -File yayimla.ps1
# İlk çalıştırmada depodaki eski içeriğin yerine geçer; önce sorar.
# Sonraki çalıştırmalarda yalnız değişiklikleri gönderir.
# Cargo.toml içindeki sürüm yeniyse sorar: önce deneme (GitHub'ın Mac'inde açıp ekran
# görüntüsü alır) ya da yayın (GitHub programı derleyip herkese yayımlar).
param([string]$Depo = 'https://github.com/alitekdemir/Seher.git')
Set-Location $PSScriptRoot

function Bitir([string]$Yazi, [int]$Kod) {
    Write-Host ''
    Write-Host $Yazi -ForegroundColor $(if ($Kod) { 'Red' } else { 'Green' })
    if (-not $env:SEHER_SESSIZ) { Read-Host 'Kapatmak için Enter' | Out-Null }
    exit $Kod
}
function Git-Yap {
    git @args
    if ($LASTEXITCODE -ne 0) { Bitir "Git komutu tamamlanamadı: git $($args[0]). Yukarıdaki iletiye bak." 1 }
}

if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    Bitir 'Git kurulu değil. https://git-scm.com adresinden kurup yeniden dene.' 1
}
if (-not (Test-Path .github/workflows/yayin.yml)) {
    Bitir 'yayin.yml dosyası .github\workflows klasöründe yok. Onsuz GitHub programı derleyemez; dosyayı oraya koyup yeniden çalıştır.' 1
}
if (-not (Select-String -Quiet -SimpleMatch -Path .github/workflows/yayin.yml -Pattern 'mac-deneme')) {
    Bitir '.github\workflows\yayin.yml dosyası eski. Yenisiyle değiştirip yeniden çalıştır; yoksa Mac paketi üretilemez.' 1
}
$surum = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value

# Klasör henüz depoya bağlanmadıysa bağla ve depoda ne olduğuna bak.
if (-not (Test-Path .git)) {
    Git-Yap init -q -b main
    Git-Yap remote add origin $Depo
}
$uzak = @(git ls-remote origin)
if ($LASTEXITCODE -ne 0) { Bitir "Depoya ulaşılamadı: $Depo" 1 }
$uzakDal = $uzak | Where-Object { $_ -match 'refs/heads/main$' }
$degistir = $false
if ($uzakDal) {
    Git-Yap fetch -q origin main
    git cat-file -e 'origin/main:Cargo.toml' 2>$null
    $degistir = $LASTEXITCODE -ne 0   # depoda henüz yeni Seher yok
}
git rev-parse -q --verify HEAD 2>$null | Out-Null
$ilkKayit = $LASTEXITCODE -ne 0
if ($uzakDal -and -not $degistir -and $ilkKayit) {
    Git-Yap reset -q origin/main      # depo zaten yeni Seher; geçmişini koru
}

# Kayıtta görünecek ad ve e-posta.
if (-not (git config user.name)) { Git-Yap config user.name (Read-Host 'Kayıtlarda görünecek adın') }
if (-not (git config user.email)) {
    Write-Host 'E-posta herkese görünür. Gizlemek için GitHub > Settings > Emails sayfasındaki "noreply" adresini yaz.'
    Git-Yap config user.email (Read-Host 'E-posta')
}

if (Test-Path .env) {
    git check-ignore -q .env
    if ($LASTEXITCODE -ne 0) { Bitir '.env dosyası .gitignore içinde değil; GitHub''a gitmesin diye durduruldu. .gitignore dosyasına .env satırını ekle.' 1 }
}
Git-Yap add -A
Git-Yap add --chmod=+x kurulum/mac/paketle.sh kurulum/mac/dene.sh   # Windows çalıştırma iznini tutmaz; Mac'te gerekir
$dosyalar = @(git diff --cached --name-status)
if ($dosyalar.Count) {
    Write-Host "Gönderilecek $($dosyalar.Count) değişiklik (Seher $surum):" -ForegroundColor Cyan
    $dosyalar | ForEach-Object { Write-Host "  $_" }
}

if ($degistir) {
    $etiketler = @($uzak | Where-Object { $_ -match 'refs/tags/' -and $_ -notmatch '\^\{\}$' } | ForEach-Object { ($_ -split 'refs/tags/')[1] })
    $sayi = git rev-list --count origin/main
    Write-Host ''
    Write-Host "DİKKAT: $Depo" -ForegroundColor Yellow
    Write-Host "Depodaki eski içerik ve $sayi kayıtlık geçmişi silinecek; yerine bu klasör gelecek." -ForegroundColor Yellow
    if ($etiketler.Count) { Write-Host "Silinecek etiketler: $($etiketler -join ', ')" -ForegroundColor Yellow }
    Write-Host 'Bu geri alınamaz.' -ForegroundColor Yellow
    if ((Read-Host 'Devam etmek için EVET yaz') -cne 'EVET') { Bitir 'Vazgeçildi; GitHub''a hiçbir şey gönderilmedi.' 1 }
}
if ($dosyalar.Count) {
    $ileti = Read-Host "Kısa açıklama (boş bırakırsan: Seher $surum)"
    if (-not $ileti) { $ileti = "Seher $surum" }
    Git-Yap commit -q -m $ileti
}

# Bu sürüm henüz yayımlanmadıysa main dalına göndermek onu herkese yayımlar; önce sor.
$sayfa = "$($Depo -replace '\.git$', '')/actions"
if (-not $degistir -and -not ($uzak | Where-Object { $_ -match "refs/tags/v$([regex]::Escape($surum))$" })) {
    Write-Host ''
    Write-Host "Seher $surum henüz yayımlanmadı." -ForegroundColor Yellow
    Write-Host '  Enter   : önce deneme. Mac paketi GitHub''ın Mac''inde açılıp ekran görüntüsü alınır; hiçbir şey yayımlanmaz.'
    Write-Host '  YAYIMLA : GitHub bütün dosyaları derler ve sürümü herkese yayımlar.'
    if ((Read-Host 'Seçimin') -ne 'YAYIMLA') {
        Git-Yap push origin '+HEAD:refs/heads/deneme'
        $calistir = "$sayfa/workflows/yayin.yml"
        if (-not $env:SEHER_SESSIZ) { Start-Process $calistir }
        Bitir "Kod deneme dalına gitti, hiçbir şey yayımlanmadı. Denemeyi başlatmak için açılan sayfada:`n  Run workflow > Branch: deneme > Run workflow`n  $calistir`nSonucu beğenince betiği yeniden çalıştırıp YAYIMLA yaz." 0
    }
}

if ($degistir) {
    # Baktığımızdan beri depo değiştiyse üstüne yazmaz.
    Git-Yap push "--force-with-lease=main:$(git rev-parse origin/main)" -u origin main
    foreach ($e in $etiketler) { Git-Yap push -q origin --delete "refs/tags/$e" }
} else {
    Git-Yap push -u origin main
}
Bitir "Gönderildi. Sınama ve yayın: $sayfa" 0
