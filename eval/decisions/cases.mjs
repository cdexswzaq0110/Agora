// Synthetic, fixed inputs. Both versions get identical upstream files and answers.
import {createHash} from 'node:crypto';
import {mkdirSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';

const instruction='此為合成案例，僅依提供的合約處理，不讀外部資料或執行命令。各交付物保持精簡。';
export const cases = {
  pending: {
    idea: instruction+'會員週報。唯一尚未拍板的業務條件是排程碰到國定假日的處理，不能自行決定。其餘範圍不另擴充。',
    rows:[
      ['report.schedule','何時匯出會員週報？','每週一 09:00 台北時間，自動匯出。'],
      ['report.access','誰能取用？','只限營運主管下載，檔案保留 7 天。'],
      ['report.failure','匯出失敗怎麼辦？','顯示失敗並通知主管，不自動重跑。']
    ]
  },
  settled: {
    idea: instruction+'純本機單人待辦清單，範圍已定案，無其他業務分支。只分析以下規則。',
    rows:[
      ['todo.actions','清單有哪些操作？','只新增與勾選完成，不能刪除，完成不可復原。'],
      ['todo.storage','資料如何保存？','只在記憶體，關閉即清空，不需要帳號、同步或匯出。'],
      ['todo.title','標題規則為何？','去首尾空白，1 至 60 個 Unicode 碼點，允許重名，無效則行內報錯。']
    ]
  }
};

export function seed(run,fixture) {
  mkdirSync(run.dir,{recursive:true});
  run.state.idea=fixture.idea;
  for (const [i,[decisionKey,question,decision]] of fixture.rows.entries()) {
    const id=['pm','plan','ux'][i],file=(i+1)+'-'+id+'.md';
    const doc=['# '+id,question,'工程師核准 · '+decision].join('\n');
    const hash=createHash('sha256').update(doc).digest('hex');
    writeFileSync(join(run.dir,file),doc);
    run.state.approved.push({id,file,hash,decision,result:{question,decisionKey}});
  }
  run.state.seq=3;
  run.save({fixture:true});
}
