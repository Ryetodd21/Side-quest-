const P=require(process.env.HOME+"/workspace/custom-skills/codixel/core/pixel.js");
const ramp=(h,n=6)=>P.hueRamp(n,{hue:h,shift:55,sat:0.55,light:[0.14,0.62]});
function tile(cols,fn){const b=new P.Buf(32,32);for(let y=0;y<32;y++)for(let x=0;x<32;x++){const v=fn(x,y);b.pset(x,y,cols[Math.max(0,Math.min(cols.length-1,v))]);}return b;}
const grass=tile(ramp(110), (x,y)=>2+((x*7+y*13)%11==0?2:0)+((x+y)%17==0?-1:0));
const roof=tile(ramp(18), (x,y)=> y%8==7?0:(x%8==0?1:3));
const water=tile(ramp(205), (x,y)=>2+(((x+y*2)%13)<2?2:0));
const wood=tile(ramp(32), (x,y)=> x%8==0?0:2+((x+y)%19==0?1:0));
const face=(()=>{const b=new P.Buf(32,32);b.rect(4,2,27,29,P.hsl(28,0.65,0.72));b.rect(4,2,27,8,P.hsl(260,0.3,0.16));b.rect(9,14,12,18,P.hsl(220,0.7,0.25));b.rect(19,14,22,18,P.hsl(220,0.7,0.25));b.pset(10,15,[255,255,255,255]);b.pset(20,15,[255,255,255,255]);b.rect(13,24,18,25,P.hsl(0,0.5,0.45));return P.selout(P.rimLight(b,ramp(28)),P.hsl(28,0.5,0.45),P.hsl(260,0.3,0.18));})();
const hud=(()=>{const b=new P.Buf(64,32);b.rect(0,0,63,31,P.hsl(222,0.75,0.22));b.rect(0,0,63,2,P.hsl(42,0.75,0.55));b.rect(4,8,43,13,P.hsl(110,0.7,0.5));b.rect(4,18,31,22,P.hsl(200,0.8,0.6));return b;})();
const boat=(()=>{const b=new P.Buf(64,32);b.poly([[6,22],[58,22],[50,29],[14,29]],P.hsl(185,0.65,0.32));b.line(32,22,32,4,P.hsl(32,0.5,0.3));b.poly([[33,5],[33,20],[52,20]],P.hsl(45,0.6,0.85));b.line(10,30,54,30,P.hsl(205,0.7,0.6));return b;})();
P.save(P.sheet([{buf:grass,label:"RUMPUT"},{buf:roof,label:"GENTING"},{buf:water,label:"AIR"},{buf:wood,label:"KAYU"},{buf:face,label:"WAJAH"},{buf:hud,label:"HUD"},{buf:boat,label:"PERAHU"}],{cols:4,scale:4}),__dirname+"/satu-gaya.png");
// dense comparison: same motif 16 logical vs 32 logical
function motif(n){const b=new P.Buf(n,n);const cols=ramp(110);for(let y=0;y<n;y++)for(let x=0;x<n;x++){let v=2;if((x*3+y*5)%(n/2)==0)v=4;if(y>n*0.7)v=1;if((x+y)%(n/2)==0)v=3;b.pset(x,y,cols[v]);}return b;}
P.save(P.sheet([{buf:motif(16),label:"SEBELUM 16",scale:8},{buf:motif(32),label:"PADAT 32",scale:4}],{cols:2}),__dirname+"/pixel-padat.png");
console.log("previews ok");
