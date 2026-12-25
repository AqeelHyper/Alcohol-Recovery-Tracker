// Renders figure.svg into one cropped PNG per layer, plus a grey "dormant"
// version of each organ, and the app icon. The boxes match src/figure.rs.
// Usage: python3 figure.py figure.svg && node render.js figure.svg OUTPUT_FOLDER
const { chromium } = require('playwright');
const fs = require('fs');
const [svgFile, out] = process.argv.slice(2);
const SCALE = 1.5;
const SOFT = { mood: 0.5 }; // Only a blur, so a small picture is enough.
// x, y, width, height on the 800 x 1000 canvas, with room for the glow.
const boxes = {
  mood: [200, 0, 400, 390], body: [30, 30, 740, 970], skin: [0, 10, 800, 990],
  immune: [70, 310, 660, 690], gut: [270, 630, 300, 340], liver: [230, 610, 310, 240],
  heart: [340, 430, 210, 290], brain: [260, 40, 280, 210], sleep: [300, 210, 200, 80],
};
const whole = new Set(['mood', 'body', 'skin']);
(async () => {
  const browser = await chromium.launch();
  for (const [name, [x, y, width, height]] of Object.entries(boxes)) {
  const page = await browser.newPage({ viewport: { width: 800, height: 1000 }, deviceScaleFactor: SOFT[name] ?? SCALE });
  await page.setContent(`<style>body{margin:0}svg{display:block}.dormant g[id]{filter:url(#dormant);opacity:.8}.dormant .glow{display:none}</style>
    <svg width="0" height="0" style="position:absolute"><filter id="dormant" x="-20%" y="-20%" width="140%" height="140%" color-interpolation-filters="sRGB">
    <feColorMatrix values=".17 .32 .08 0 .10  .2 .38 .1 0 .20  .2 .4 .1 0 .25  0 0 0 1 0"/></filter></svg>${fs.readFileSync(svgFile, 'utf8')}`);
    for (const dormant of whole.has(name) ? [false] : [false, true]) {
      await page.evaluate(([name, dormant]) => {
        document.body.className = dormant ? 'dormant' : '';
        for (const g of document.querySelectorAll('svg > g[id]')) g.style.display = g.id === name ? '' : 'none';
      }, [name, dormant]);
      await page.screenshot({ path: `${out}/${name}${dormant ? '-dormant' : ''}.png`, clip: { x, y, width, height }, omitBackground: true });
    }
    await page.close();
  }
  // The app icon: the living heart on the app's background.
  const page = await browser.newPage({ viewport: { width: 256, height: 256 } });
  await page.setContent(`<style>body{margin:0}svg{width:256px;height:256px;border-radius:58px;background:radial-gradient(circle at 50% 45%,#2A6B7E,#0B2530 85%)}</style>${fs.readFileSync(svgFile, 'utf8')}`);
  await page.evaluate(() => {
    document.querySelector('svg').setAttribute('viewBox', '331 463 222 222');
    for (const g of document.querySelectorAll('svg > g[id]')) if (g.id !== 'heart') g.remove();
  });
  await page.screenshot({ path: `${out}/icon.png`, omitBackground: true });
  await browser.close();
})();
