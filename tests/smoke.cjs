const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
(async () => {
  const browser = await chromium.launch({headless:true});
  try {
    const page = await browser.newPage({viewport:{width:393,height:873},acceptDownloads:true});
    const errors=[];
    page.on('pageerror', e => errors.push(e.message));
    await page.goto(pathToFileURL(path.resolve('index.html')).href);
    await page.waitForFunction(() => typeof pixels !== 'undefined' && pixels && pixels.length > 0);
    await page.selectOption('#preset','Дробление');
    const snapshot = () => page.evaluate(() => {
      seek(120);
      return {parts:sim.parts.map(p=>[p.x,p.y,p.rot,p.area]), count:sim.particles.length, stains:sim.stains.length};
    });
    const first = await snapshot();
    assert.ok(first.parts.length > 10);
    assert.ok(first.count > 0);
    assert.deepEqual(await snapshot(),first,'fixed seed must be deterministic');
    await page.selectOption('#target','1');
    const selective = await page.evaluate(() => {
      seek(60);
      return {count:sim.parts.length, onlyHead:sim.parts.every(p=>p.z===1), intact:sim.intact.getContext('2d').getImageData(0,0,source.width,source.height).data.some((v,i)=>i%4===3&&v>0)};
    });
    assert.ok(selective.count>0 && selective.onlyHead && selective.intact);
    const [download] = await Promise.all([page.waitForEvent('download'),page.click('#sheet')]);
    assert.equal(download.suggestedFilename(),'destroy-atlas-6x8-384x256.png');
    assert.equal(await download.failure(),null);
    const [project] = await Promise.all([page.waitForEvent('download'),page.click('#save')]);
    const file = await project.path();
    await page.locator('#projectFile').setInputFiles(file);
    await page.waitForFunction(()=>document.getElementById('status').textContent==='Проект открыт');
    assert.equal(await page.locator('#target').inputValue(),'1');
    await page.selectOption('#preset','Замедленный разлёт');
    assert.equal(await page.locator('#time').getAttribute('max'),'1440');
    await page.selectOption('#maskType','noise');
    const masked=await page.evaluate(()=>{ $('maskDensity').value=0; invalidate();seek(120);return sim.parts.length;});
    assert.equal(masked,0);
    await page.evaluate(()=>{ $('maskDensity').value=100; invalidate();seek(120); });
    assert.ok(await page.evaluate(()=>sim.parts.length>0));
    await page.selectOption('#pixelMode','on');
    await page.evaluate(()=>seek(120));
    const touchPage=await browser.newPage({viewport:{width:393,height:873},hasTouch:true,isMobile:true});
    await touchPage.goto(pathToFileURL(path.resolve('index.html')).href);
    const overlay=touchPage.locator('#power + .range-touch');
    await overlay.scrollIntoViewIfNeeded();
    assert.ok(await overlay.isVisible());
    const before=await touchPage.locator('#power').inputValue();
    const box=await overlay.boundingBox();
    await touchPage.touchscreen.tap(box.x+box.width*.8,box.y+box.height/2);
    assert.equal(await touchPage.locator('#power').inputValue(),before,'touch tap must not change range');
    await touchPage.close();
    assert.deepEqual(errors,[]);
    console.log('PASS: startup, deterministic simulation, selective destruction, PNG atlas, project round-trip, mobile viewport');
  } finally {await browser.close();}
})().catch(err => {console.error(err);process.exit(1);});
