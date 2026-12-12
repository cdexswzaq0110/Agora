// Deterministic frames for Lemo Opuscar's local renderer.
const ctx = document.querySelector('canvas').getContext('2d');
const stations = [
  ['01   PM + SA','需求','取消逾時後，怎麼知道是否成功？','#ffb659'],
  ['02   SD + DBA','契約','查原訂單狀態，同筆退款只記一次。','#65dec5'],
  ['03   DEV + QA','測試','模擬重送，驗證帳上只有一筆退款。','#aab4ff'],
  ['04   SRE','監控','追蹤待確認訂單，超過時限通知值班人員。','#f88884']
];
function box(x,y,w,h,color) {
  ctx.fillStyle = color;
  ctx.fillRect(x,y,w,h);
}
function label(text,x,y,size,color='#f6f2e8') {
  ctx.font = 'bold '+size+'px "Microsoft JhengHei",sans-serif';
  ctx.fillStyle=color;
  ctx.fillText(text,x,y);
}
window.DUR = 12;
window.render = t => {
  const i = Math.min(3,Math.floor(t/3));
  const phase = t%3 / 3;
  const x = 300+440*i+(i<3?440:0)*(0.5-0.5*Math.cos(Math.PI*Math.max(0,phase*3-2)));
  box(0,0,1920,1080,'#101d2a');
  label('AGORA    /    ENGINEERING NOTES                                      01     ↘     04',110,98,32,'#92adc0');
  label('取消訂單，卻沒收到回應',105,226,82);
  for(let j=0;j<4;j++) {
    const [team,step,,color]=stations[j], left=100+440*j;
    box(left,320,400,415,j===i?color:'#345069');
    box(left+5,325,390,405,'#162c40');
    label(team,left+35,395,34,color);
    label(step,left+35,478,48);
    box(left,620,440,25,'#091623');
    box(left,625,440,6,j<=i?color:'#345069');
    const press=j===i?Math.max(0,Math.sin(Math.PI*phase*1.5))*63:0;
    box(left+185,500,30,press+10,'#91a5af');
    box(left+132,505+press,136,18,color);
    for(let k=0;k<6;k++) {
      ctx.beginPath();ctx.arc(left+45+k*62,682,16,0,Math.PI*2);
      ctx.strokeStyle='#7891a7';ctx.lineWidth=5;ctx.stroke();
      ctx.beginPath();ctx.arc(left+45+k*62,682,8,t*4,t*4+2);
      ctx.strokeStyle=color;ctx.stroke();
    }
  }
  box(x-39,589,78,49,'#fff3d8');
  box(x-28,598,47,7,'#203349');
  box(x-28,615,31,7,'#203349');
  label(stations[i][2],100,887,59,stations[i][3]);
  box(100,987,1720,6,'#345069');box(100,987,t/12*1720,6,stations[i][3]);
};
window.render(0);
window.READY=true;
