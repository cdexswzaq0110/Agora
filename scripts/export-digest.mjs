import {readFileSync,writeFileSync,renameSync} from 'node:fs';
import {resolve} from 'node:path';
import {isIP} from 'node:net';
import {pathToFileURL} from 'node:url';

export function selectDigest(digest, numbers) {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(digest.date) || !numbers.length) throw Error('請指定日期正確的情報和公開項目編號');
  const items = [...new Set(numbers)].map(n=>{
    const item=digest.items.find(i=>i.n===n);
    if(!item || !Number.isSafeInteger(n) || n<1 || !item.title?.trim()) throw Error('找不到項目 '+n);
    const url=new URL(item.url);
    if(url.protocol!=='https:' || url.username || url.password || url.search || url.hash ||
        !url.hostname.includes('.') || isIP(url.hostname) || /\.(local|internal|localhost)$/.test(url.hostname))
      throw Error('僅接受無參數的公開 HTTPS 網址，請手動審查項目 '+n);
    return {title:item.title.trim(),url:url.href};
  });
  return {date:digest.date,items};
}

if(process.argv[1] && import.meta.url===pathToFileURL(process.argv[1]).href) {
  const [file, numbers, site] = process.argv.slice(2);
  if(!file || !numbers) throw Error('用法 node scripts/export-digest.mjs 情報.json 1,3 [本機網站目錄]');
  const entry=selectDigest(JSON.parse(readFileSync(file,'utf8')),numbers.split(',').map(Number));
  console.log(JSON.stringify(entry,null,2));
  if(site) {
    const target=resolve(site,'notes/daily.json');
    const days=JSON.parse(readFileSync(target,'utf8'));
    if(days.some(d=>d.date===entry.date)) throw Error('同日內容已存在，請手動合併');
    writeFileSync(target+'.tmp',JSON.stringify([entry,...days],null,2)+'\n',{flag:'wx'});
    renameSync(target+'.tmp',target);
  }
}
