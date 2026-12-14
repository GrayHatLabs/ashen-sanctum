# Open the level editor in your default browser (Chrome or Edge recommended: they can save
# straight into the levels/ folder). Refreshes the editor's catalog from the game when a WSL build
# exists, and the sprite thumbnails. -Prefab opens the Prefab mode (hand-made rooms for the random dungeons).
param([switch]$Prefab)
$bin = '/root/.cache/ashensanctum-target/release/ashensanctum'
wsl -d Ubuntu -u root -- bash -c "cd /mnt/d/projects/AshenSanctum && test -x $bin && $bin --export-catalog tools/level-editor/catalog.js" | Out-Null
python D:\projects\AshenSanctum\tools\level-editor\make_thumbs.py | Out-Null
if ($Prefab) { Start-Process D:\projects\AshenSanctum\tools\level-editor\prefab.html }
else { Start-Process D:\projects\AshenSanctum\tools\level-editor\index.html }
