const fs = require('fs');
const xml = fs.readFileSync('D:/BO/Black-Ops-II-Sound-Studio/Resources/Names.xml', 'utf8');
const regex = /<Entry Hash=\"([a-fA-F0-9]+)\" Path=\"([^\"]+)\" \/>/g;
const map = {};
let match;
while ((match = regex.exec(xml)) !== null) {
  const hash = parseInt(match[1], 16) | 0;
  map[hash] = match[2];
}
if (!fs.existsSync('D:/BO/bo2-sound-studio/src-tauri/assets')) {
  fs.mkdirSync('D:/BO/bo2-sound-studio/src-tauri/assets', { recursive: true });
}
fs.writeFileSync('D:/BO/bo2-sound-studio/src-tauri/assets/names.json', JSON.stringify(map));
console.log('Done! Keys: ' + Object.keys(map).length);
