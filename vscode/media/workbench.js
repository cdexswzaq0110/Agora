'use strict';
window.agoraWorkbench=function(api){
  const root=document.getElementById('workbench');
  const $=s=>root.querySelector(s);
  const esc=s=>String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
  const send=(action,params={})=>api.postMessage({type:'team',action,...params});
  const stack={language:'語言',framework:'框架',storage:'儲存',http:'HTTP',testing:'測試工具'};
  const icon=(d)=>'<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="'+d+'"/></svg>';
  const play=icon('M6 4L20 12L6 20Z'),stop=icon('M5 5H19V19H5Z'),tick=icon('M4 12l5 5L20 6');
  const docIcon=icon('M5 3h9l5 5v13H5z M14 3v6h5 M9 13h6 M9 17h4');
  const arrow=icon('M4 12h16 M14 6l6 6-6 6');
  root.innerHTML=`
    <header><div class="switch"><button id="teamTab" class="sel">團隊工作台</button><button id="quickTab">小修改</button></div><button id="jump" hidden>看決策</button><button id="change" hidden>換流程</button></header>
    <div class="board">
      <div id="connect"></div>
      <div id="err" role="alert" hidden></div>
      <section id="launch">
        <div class="kicker">AGORA　/　01 — 11</div>
        <h2>這次想解決什麼問題？</h2>
        <p>PM 會先釐清目標，再交給設計、開發與驗收團隊。</p>
        <label for="idea">需求或 @文件完整路徑</label>
        <textarea id="idea" rows="5" placeholder="誰遇到什麼困難？怎麼知道改善了？&#10;接續同名流程可留白。"></textarea>
        <label for="job">流程名稱</label><input id="job" value="default" maxlength="60" spellcheck="false">
        <label for="lead">主責與獨立審查</label>
        <select id="lead"><option value="gpt">GPT 主責　→　Claude 審查</option><option value="claude">Claude 主責　→　GPT 審查</option></select>
        <div id="models"></div>
        <label for="engineering">PM 與 UX/UI 模型</label>
        <select id="engineering"><option value="auto">自動分級 · 6.1 Sol 或 Sonnet</option><option value="tier2">進階 · 6.2 Sol 或 Opus</option></select>
        <label class="inline"><input type="checkbox" id="fallback">最高階不可用時允許第 2 級 high</label>
        <button id="begin" class="main">${play} 開始或接續</button>
        <p id="cost"></p>
        <details><summary>11 站如何交接？</summary><p>PM → 總規劃 → UX/UI → SA → Architect → SD → DBA → Dev → QA → DevOps/SRE → 最終核對。實作與驗證由你確認指令，最後看過差異再套用。</p></details>
      </section>
      <div id="stage" hidden>
        <div id="project"></div>
        <div class="row between"><button id="expand" aria-expanded="false"></button><div class="switch"><button id="eng" class="sel">工程師</button><button id="pm">PM</button></div></div>
        <nav id="rail" aria-label="角色時間軸"></nav>
        <div id="doc"></div>
        <div id="gate"></div>
        <div id="handoff"></div>
      </div>
      <div id="talk" hidden>
        <div id="messages" aria-live="polite"></div>
        <div class="row"><select id="intent" aria-label="對話模式"><option value="ask">旁問</option><option value="comment">下版插話</option><option value="revise">停止並修改</option><option value="extra">增加產出</option></select>
        <select id="target" aria-label="指定角色"></select><button id="halt">${stop} 停止</button></div>
        <input id="extra" hidden placeholder="交付物名稱" aria-label="新增產出名稱">
        <div class="compose"><textarea id="msg" rows="2" aria-label="傳給團隊"></textarea><button id="send" class="main" aria-label="送出">${arrow}</button></div>
        <div id="hint"></div>
      </div>
    </div>`;
  let state={},run,selected,pm=false,open=false,setup=false,seen='',lastDoc='',lastGate='',serial=0;
  let rendering=Promise.resolve();
  const models=()=>$('#models').textContent=$('#lead').value==='gpt'?'6.1 Sol · 6.2 Sol · 總規劃和最終核對限用 6.3 Astra 各一次':'Sonnet · Opus · 總規劃和最終核對用 Opus high';
  models();
  $('#lead').onchange=models;
  function mode(quick){
    document.body.classList.toggle('quick-mode',quick);
    $('#quickTab').classList.toggle('sel',quick);
    $('#teamTab').classList.toggle('sel',!quick);
    if(quick && state.deadline)send('timer',{paused:true});
  }
  $('#quickTab').onclick=()=>mode(true);
  $('#jump').onclick=()=>{
    if(state.deadline)send('timer',{paused:true});
    $('#gate').scrollIntoView({block:'center'});
  };
  $('#teamTab').onclick=()=>mode(false);
  $('#begin').onclick=()=>{
    setup=false;
    selected=null;
    send('start',{name:$('#job').value.trim(),idea:$('#idea').value,lead:$('#lead').value,engineering:$('#engineering').value,demo:!!demo,fallback:$('#fallback').checked});
  };
  $('#change').onclick=()=>{setup=!setup;if(setup)send('timer',{paused:true});render();};
  $('#expand').onclick=()=>{open=!open;timeline();};
  const seconds=ms=>Math.max(0,Math.floor(ms/1000));
  const duration=ms=>seconds(ms)>=60?Math.floor(seconds(ms)/60)+'分 '+seconds(ms)%60+'秒':seconds(ms)+'秒';
  const metrics=s=>esc(s.models.join(' + ')||s.plan)+' · <span data-time="'+s.id+'"></span> · '+(s.tokens==null?'—':s.tokens.toLocaleString())+' tokens';
  const target=()=>run.stages.find(x=>x.id===selected);
  function timeline(){
    $('#expand').textContent=(open?'▴ 收合':'▾ 全部角色')+'　'+run.count+' / 11';
    $('#expand').setAttribute('aria-expanded',String(open));
    $('#rail').classList.toggle('full',open);
    $('#rail').innerHTML=run.stages.map((s,i)=>`<button data-role="${s.id}" aria-label="${esc(s.name+' '+s.status)}" aria-current="${selected===s.id}" data-status="${s.status}" title="${esc(s.name+' · '+s.status)}"><span>${s.status==='已核准'?'✓':String(i+1).padStart(2,'0')}</span><b>${esc(s.name)}</b><small>${s.status}</small><em>${metrics(s)}</em></button>`).join('');
    times();
  }
  function times(){
    root.querySelectorAll('[data-time]').forEach(el=>{
      const s=run.stages.find(x=>x.id===el.dataset.time);
      el.textContent=s.started?duration(s.elapsed+Date.now()-s.started):s.elapsed?duration(s.elapsed):'—';
    });
    if($('#countdown'))$('#countdown').textContent=Math.ceil(Math.max(0,state.deadline-Date.now())/1000)+' 秒後用預設';
    $('#jump').textContent=state.deadline?'暫停 '+Math.ceil(Math.max(0,state.deadline-Date.now())/1000)+'s':'看決策';
  }
  setInterval(times,1000);
  const diagram=src=>'<div class="graph"><pre>'+esc(src)+'</pre></div>';
  function rich(text){
    return String(text||'').split(/```mermaid\s*\n([\s\S]*?)\n\s*```/gi).map((s,i)=>i%2?diagram(s):'<div class="prose">'+esc(s.trim())+'</div>').join('');
  }
  function draw(){
    for(const el of root.querySelectorAll('.graph pre')){
      const src=el.textContent.trim();
      rendering=rendering.then(async()=>{
        if(!el.isConnected)return;
        try {
          if(!window.mermaid || /%%\{|^---|^\s*click\s|<\s*(script|iframe|style|image)|javascript:|https?:\/\//im.test(src)||src.length>15000) throw Error('圖解包含不支援的格式');
          const {svg}=await window.mermaid.render('agGraph'+(++serial),src);
          const node=new DOMParser().parseFromString(svg,'image/svg+xml').documentElement;
          if(node.localName!=='svg')throw Error('SVG 格式錯誤');
          node.querySelectorAll('script,foreignObject,iframe,image,a,animate,set').forEach(n=>n.remove());
          for(const n of [node,...node.querySelectorAll('*')]) for(const a of [...n.attributes])
            if(/^on/i.test(a.name)||(/href$/i.test(a.name)&&!a.value.startsWith('#'))) n.removeAttribute(a.name);
          node.setAttribute('role','img');
          node.setAttribute('aria-label','角色交付圖解');
          el.replaceWith(node);
        }catch {el.before('圖解無法顯示，請退回角色修正 Mermaid。');}
      });
    }
  }
  window.mermaid?.initialize({startOnLoad:false,securityLevel:'strict',htmlLabels:false,flowchart:{htmlLabels:false},suppressErrorRendering:true,
    theme:'base',themeVariables:{primaryColor:'#e4f6f3',primaryBorderColor:'#27726e',primaryTextColor:'#183738',lineColor:'#426565',fontFamily:'Segoe UI, Microsoft JhengHei, sans-serif',fontSize:'14px'}});
  function documentView(s){
    const a=s.doc,r=a?.result;
    const key=JSON.stringify([run.dir,selected,a?.file,a?.decision,pm,s.old,s.inbox,s.status]);
    if(lastDoc===key)return;
    lastDoc=key;
    const outputs=Object.entries(s.outputs).map(([k,v])=>`<details><summary>${esc(k)}</summary><p>${esc(v)}</p>${rich(r?.outputs?.[k])}</details>`).join('');
    const review=r?.review;
    $('#doc').innerHTML=`<div class="row between"><h2>${esc(s.name)}</h2><strong class="badge">${s.status}</strong></div>
      <div class="meta">${metrics(s)}</div>
      ${s.inbox.map(t=>'<p class="inbox">指定意見 · '+esc(t)+'</p>').join('')}
      ${a?`<h3>${pm?'本階段成品':'交付摘要'}</h3><div class="prose">${esc(r.summary)}</div>${a.decision?'<p>已核准 · '+esc(a.decision)+'</p>':''}
      ${review?`<details class="review"><summary>獨立審查 · ${esc(({passed:'通過',blocked:'需修改',failed:'未完成',skipped:'未執行'})[review.status])}　${esc(review.by)}</summary>
        ${esc(review.reason)}${(review.objections||[]).map(o=>'<p><b>'+esc(o.severity+' · '+o.output)+'</b> '+esc(o.claim)+'<br>'+esc(o.evidence)+'</p>').join('')||'無其他異議'}</details>`:''}
      ${pm?'<h3>驗收時請確認</h3>'+rich(r.outputs['驗收矩陣']||r.outputs['Test Case']||r.outputs['Verification']||r.why):
        '<h3>圖解用途</h3><p>'+esc(s.diagram)+'</p>'+diagram(r.diagram)+'<h3>規格與交付物 · '+Object.keys(s.outputs).length+'</h3>'+outputs}
      <button data-open="${esc(a.file)}">${docIcon} 開啟 ${esc(a.file)}</button>`:
      '<h3>要解決的問題</h3><p>'+esc(s.pain)+'</p><h3>預計圖解</h3><p>'+esc(s.diagram)+'</p>'+outputs}
      ${s.old.length?'<details><summary>失效版本 · '+s.old.length+'</summary>'+s.old.map(f=>'<button data-open="'+esc(f)+'">'+esc(f)+'</button>').join('')+'</details>':''}
      <details><summary>角色責任與交接</summary><p>${esc(s.pain)}</p><p>交給 ${esc(s.to)}</p>${Object.entries(s.tracks||{}).map(([k,v])=>'<p>'+esc(k+' · '+v)+'</p>').join('')}</details>`;
    draw();times();
  }
  function decision(){
    const a=target().doc;
    const key=[run.dir,run.draft,selected,run.building,state.busy,state.error,run.closed,run.fix].join('|');
    if(key!==lastGate){
      lastGate=key;
      let html='';
      if(selected!==run.active && run.active) html='<button data-role="'+run.active+'">回到目前階段 '+arrow+'</button>';
      else if(state.busy || run.session) html='<p role="status">'+esc(state.stopping?'正在確認停止…':state.info||'處理中…')+'</p>';
      else if(run.fix) html=`<h3>建議修改方案</h3><div class="prose">${esc(run.fix)}</div><button id="fix" class="main">採用並重做</button>`;
      else if(run.building) html=`<h3>確認隔離實作</h3><p>${run.demo?'模擬寫入暫存 worktree，驗證固定指令。':'Git worktree + Docker · 僅使用已提交的版本。'}</p>
        <label for="testCmd">驗證指令</label><input id="testCmd" value="${esc(run.verification||state.suggested)}" ${run.demo?'readonly':''}>
        <button id="build" class="main">確認指令並開始實作</button>`;
      else if(run.draft && a?.file===run.draft){
        const r=a.result;
        if(['skipped','failed'].includes(r.review?.status)) html='<p>審查未完成，暫停核准。</p><button id="rereview">重試獨立審查</button>';
        else {
          const choices=r.options.map((option,i)=>{
            const [label,good,bad]=option.split(/[｜|]/),rec=i+1===r.recommend;
            return `<label class="choice"><input type="radio" name="choice" value="${i+1}" ${rec?'checked':''}><span><b>${esc(label)}</b> ${good&&rec?'<small>推薦 · 預設</small>':''}
              ${good?'<div>優點　'+esc(good)+'</div><div>代價　'+esc(bad)+'</div>':''}</span></label>`;
          }).join('');
          html=`<h3>${esc(r.question)}</h3>${choices}<p>${esc(r.why)}</p>
            ${a.id==='arch' && r.stack?'<h3>技術選型</h3><p>變更後會先重做架構與獨立審查。</p>'+Object.entries(stack).map(([key,label])=>`<label for="st-${key}">${label}</label><select id="st-${key}" data-stack="${key}">${r.stack[key].slice(0,2).map((v,i)=>'<option value="'+esc(v)+'">'+esc(v)+(i?' · 替代':' · 推薦')+'</option>').join('')}</select><p>${esc(r.stack[key][2])}</p>`).join(''):''}
            <textarea rows="2" id="note" aria-label="核准意見" placeholder="補充核准意見，或在下方指定修改"></textarea><div id="timer"></div>
            <button class="main" id="approve">${tick} 核准並繼續</button>`;
        }
      } else if(run.active&&!run.closed) html='<button id="next" class="main">繼續目前階段</button>';
      $('#gate').innerHTML=html;
      $('#gate').hidden=!html;
    }
    if($('#timer'))$('#timer').innerHTML=state.deadline?'<span id="countdown"></span><button id="pauseTime">暫停倒數</button>':state.paused && a?.resolution?.kind==='ask'?'<button id="resumeTime">重新倒數 60 秒</button>':'';
    times();
  }
  function render(){
    const active=run && !setup;
    $('#err').hidden=!state.error;
    $('#err').textContent=state.error||'';
    $('#launch').hidden=!!active;
    $('#change').hidden=!run;
    $('#change').disabled=!!state.busy;
    $('#change').textContent=setup?'返回':'換流程';
    $('#begin').disabled=!!state.busy;
    $('#stage').hidden=$('#talk').hidden=!active;
    $('#jump').hidden=!active||!run.draft||state.busy;
    if(!active)return;
    const cursor=run.name+run.dir+run.count+run.active+run.draft+run.building;
    if(!selected||seen!==cursor){
      selected=run.active||'final';seen=cursor;
      $('#target').innerHTML=run.stages.map(s=>'<option value="'+s.id+'">'+esc(s.name)+'</option>').join('');
      $('#target').value=selected;
    }
    $('#project').innerHTML=`<div class="row between"><b>${esc(run.name)}</b><span class="badge">${run.demo?'全程模擬':run.lead==='gpt'?'GPT 主責':'Claude 主責'}</span></div>
    <details><summary>${esc(run.folder.split(/[\\/]/).pop())} · ${run.calls}/36 回合預留</summary><p>專案　${esc(run.folder)}</p><p>紀錄　${esc(run.dir)}</p><p>審查　${esc(run.reviewer)}</p>${run.decisions.map(d=>'<p>'+esc(d.file+' · '+d.answer)+'</p>').join('')}</details>`;
    timeline();
    decision();
    documentView(target());
    const b=run.build;
    $('#handoff').innerHTML=(run.workspace?'<h3>隔離工作區</h3><p>'+esc(run.workspace)+'</p>':'')+
      (b?`<button data-open="${esc(b.file)}">${docIcon} 查看差異</button>
      ${!pm&&!run.closed?(b.files||[]).map(f=>'<button data-source="'+esc(f.path)+'">'+esc(f.path)+'</button>').join(''):''}
      ${run.closed?'<h3>'+(run.applied?'已套用':'已丟棄')+'</h3>':!run.active?'<div class="row"><button class="main" id="apply">套用差異</button><button id="discard">丟棄</button></div>':''}`:'');
    $('#halt').disabled=(!state.busy&&!run.session)||state.stopping;
    $('#send').disabled=state.stopping||($('#intent').value==='ask'&&state.asking);
    $('#messages').innerHTML=run.chat.map(c=>'<div><b>'+esc(c.who)+'</b>　'+esc(c.text)+'</div>').join('')+(state.asking?'<p>回答中…主工作繼續執行</p>':'');
    $('#messages').scrollTop=$('#messages').scrollHeight;
  }
  function chatMode(){
    const x=$('#intent').value;
    $('#target').hidden=x==='ask';
    $('#extra').hidden=x!=='extra';
    $('#msg').placeholder=({ask:'現在在做什麼？',comment:'下次撰寫時請補上…',revise:'指定段落和修改方式，例如 API 逾時…',extra:'這份產出要解決什麼問題？'})[x];
    $('#hint').textContent=({ask:'進度本機回答，其他旁問另用一回合。',comment:'不中斷，只送給指定角色下次撰寫。',revise:'停止當前工作，從指定角色重做，下游失效。',extra:'新增交付物並從該角色重做。'})[x];
  }
  $('#intent').onchange=()=>{chatMode();render();};chatMode();
  const pause=()=>{if(state.deadline)send('timer',{paused:true});};
  $('#gate').addEventListener('input',pause);
  $('#msg').addEventListener('input',()=>{if($('#intent').value!=='ask')pause();});
  $('#msg').onkeydown=e=>{if(e.key==='Enter'&&!e.shiftKey&&!e.isComposing){e.preventDefault();$('#send').click();}};
  root.addEventListener('click',e=>{
    const b=e.target.closest('button');
    if(!b || !run)return;
    if(b.dataset.role){selected=b.dataset.role;$('#target').value=selected;open=false;render();return;}
    if(b.dataset.open)return send('open',{file:b.dataset.open});
    if(b.dataset.source)return send('source',{file:b.dataset.source});
    switch(b.id){
      case 'eng':case 'pm':pm=b.id==='pm';$('#eng').classList.toggle('sel',!pm);$('#pm').classList.toggle('sel',pm);render();break;
      case 'halt':send('pause');break;
      case 'send':{
        const x=$('#intent').value,text=$('#msg').value.trim(),extra=$('#extra').value.trim();
        if(!text || (x==='extra'&&!extra))return;
        send(x==='extra'?'revise':x,{text,role:$('#target').value,extra:x==='extra'?extra:undefined});
        $('#msg').value='';break;
      }
      case 'pauseTime':case 'resumeTime':send('timer',{paused:b.id==='pauseTime'});break;
      case 'approve':send('approve',{file:run.draft,choice:Number($('input[name="choice"]:checked').value),note:$('#note').value,
        choices:Object.fromEntries([...root.querySelectorAll('[data-stack]')].map(n=>[n.dataset.stack,n.value]))});break;
      case 'rereview':send('rereview',{file:run.draft});break;
      case 'fix':send('revise',{role:run.active,text:run.fix});break;
      case 'build':send('build',{verify:$('#testCmd').value});break;
      case 'next':send('next');break;
      case 'apply':case 'discard':send(b.id,{file:run.build.file});break;
    }
  });
  let demo=false;
  window.addEventListener('message',({data:m})=>{
    if(m.type==='workbench'){state=m;run=m.run;render();}
    if(m.type==='state'){
      demo=m.server.demo===true;
      $('#connect').textContent=(m.server.state==='up'?(demo?'模擬 · ':'訂閱 · ')+m.server.version:'尚未連線 · 開始時啟動')+'　'+(m.folder?.split(/[\\/]/).pop()||'未開啟資料夾');
      $('#connect').title=m.folder||'';
      $('#cost').textContent=demo?'全程模擬 · 固定訂單案例，不使用模型額度。':'使用已登入的 CLI 訂閱。每個流程最多預留 36 回合。一般選項 60 秒後採用預設，編輯會暫停。';
    }
    if(m.type==='teamFocus'){
      mode(false);setup=false;
      if(m.action==='pm')$('#pm').click();
      if(m.action==='ask'){$('#intent').value='ask';chatMode();$('#msg').focus();}
      if(m.action==='start'){render();if(!run)$('#idea').focus();}
    }
    if(m.type==='prefill')mode(true);
  });
};
