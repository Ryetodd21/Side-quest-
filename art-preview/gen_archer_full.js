// Preview archer full Muse N One (Codixel): Short/Long/
// Great stance, ease-out draw, hold breathing, release.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 720, H = 300;
const ink=[22,20,38],cream=[255,243,214],gold=[255,196,84];
const teal=[28,128,132],navy=[52,56,96],skin=[242,196,150];
const wood=[150,100,60],grass=[74,140,74],dark=[46,96,52];
const b = new P.Buf(W,H); b.rect(0,0,W,H,grass);
b.rect(0,240,W,H,dark); b.rect(0,0,W,34,ink);
P.text(b,12,10,"ARCHER FULL - SHORT / LONG / GREAT",gold,2);
function archer(x,len,lean,label,sub){
  b.rect(x-105,48,x+105,66,ink);
  P.text(b,x-98,53,label,gold,1);
  const hip=[x-lean,170], chest=[x-lean*2,118], head=[x-lean*2,96];
  // kaki depan lurus, belakang menekuk
  for(const o of [-3,0,3]){
    b.line(hip[0]+o,hip[1],x+34+o,232,navy);
    b.line(hip[0]+o,hip[1],x-38+o,198,navy);
    b.line(x-38+o,198,x-48+o,232,navy);
    b.line(hip[0]+o*2,hip[1],chest[0]+o*2,chest[1],teal);
  }
  b.rect(hip[0]-14,hip[1]-8,hip[0]+14,hip[1]+8,teal);
  b.blob(head[0],head[1],13,skin); b.blob(head[0]-3,head[1]-8,10,ink);
  const grip=[x+52,112], nock=[x+2,112], tip=[x+96,112];
  // limb menekuk ke belakang (deformasi)
  let prev=null;
  for(let i=0;i<=8;i++){const a=-1.22+2.44*i/8;
    const px=grip[0]-12+Math.cos(a)*14-Math.pow(Math.abs(Math.sin(a)),2)*10;
    const py=grip[1]+Math.sin(a)*len;
    if(prev)b.line(prev[0],prev[1],px,py,wood); prev=[px,py];}
  const top=[grip[0]-18,grip[1]-len+8],bot=[grip[0]-18,grip[1]+len-8];
  b.line(top[0],top[1],nock[0],nock[1],cream);
  b.line(nock[0],nock[1],bot[0],bot[1],cream);
  b.line(nock[0],nock[1],tip[0],tip[1],wood);
  b.blob(tip[0],tip[1],4,cream);
  // lengan grip + siku tarik segaris bahu
  b.line(chest[0],chest[1],grip[0],grip[1],skin);
  b.line(chest[0],chest[1],x-34,116,skin);
  b.line(x-34,116,nock[0],nock[1],skin);
  P.text(b,x-98,252,sub,cream,1);
}
archer(120,52,0,"SHORTBOW 0.55/1.0","EASE-OUT DRAW");
archer(360,66,8,"LONGBOW 0.75/1.15","HOLD BREATHING");
archer(600,84,18,"GREATBOW 1.0/1.4","LEAN BACK +2");
P.text(b,12,278,"RELEASE RECOIL SNAP - STRING IK - SPINAL TWIST - ROLLING SHOT",gold,1);
P.save(b, __dirname + "/archer-full.png");
console.log("archer-full.png");
