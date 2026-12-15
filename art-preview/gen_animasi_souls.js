// Preview animasi pedang+tameng Souls (Codixel): stance rendah,
// anticipation, action+counter-balance, recovery/block recoil.
const P=require(process.env.HOME+"/workspace/custom-skills/codixel/core/pixel.js");
const b=new P.Buf(512,200);
const sky=[38,52,84],ground=[52,92,52],groundD=[38,70,40],ink=[22,20,36];
const gi=[34,118,124],giD=[24,84,92],hak=[48,52,92],skin=[242,196,150];
const gold=[255,196,84],mar=[150,44,56],steel=[226,234,244],shield=[92,70,150];
b.rect(0,0,511,199,sky);
for(let i=0;i<4;i++){const x=i*128;b.rect(x,150,x+127,199,i%2?groundD:ground);
 b.rect(x+6,8,x+121,20,ink);}
function hero(x,y,crouch,twist,swordA,shieldF,step,recoil){
 const hip=y-crouch,shY=hip-34;
 // kaki IK: depan melangkah, belakang menahan, lutut depan
 b.line(x-4,hip,x-14-recoil*8,hip+16,hak);b.line(x-14-recoil*8,hip+16,x-16-recoil*10,y,hak);
 b.line(x+5,hip,x+14+step,hip+15,hak);b.line(x+14+step,hip+15,x+12+step,y,hak);
 b.rect(x-20-recoil*10,y-3,x-9-recoil*10,y,ink);b.rect(x+7+step,y-3,x+19+step,y,ink);
 // torso twist + lean recoil
 const lean=recoil*-10+twist*4;
 b.poly([[x-13,hip],[x+13,hip],[x+11+lean,shY],[x-11+lean,shY]],gi);
 b.poly([[x-13,hip],[x-3,hip],[x-4+lean,shY],[x-11+lean,shY]],giD);
 b.rect(x-13,hip-7,x+13,hip-2,mar);b.rect(x-3,hip-6,x+3,hip-3,gold);
 // kepala sanggul hachimaki
 b.rect(x-8+lean,shY-17,x+8+lean,shY-2,skin);
 b.rect(x-9+lean,shY-19,x+9+lean,shY-13,ink);
 b.rect(x-9+lean,shY-14,x+9+lean,shY-11,mar);
 b.rect(x-3+lean,shY-25,x+3+lean,shY-19,ink);
 // tameng kiri depan / tertarik belakang
 const sx=x-24+shieldF, sy=shY+8+recoil*4;
 b.line(x-10+lean,shY+4,sx+8,sy,giD);
 b.poly([[sx,sy-20],[sx+17,sy-16],[sx+17,sy+18],[sx,sy+23]],shield);
 b.rect(sx,sy-20,sx+17,sy-16,gold);b.rect(sx,sy+18,sx+17,sy+23,gold);
 b.blob(sx+8,sy+1,5,gold);b.blob(sx+8,sy-10,3,mar);
 // lengan+pedang kanan sudut fase
 const hx=x+16+lean+Math.cos(swordA)*10, hy=shY+8+Math.sin(swordA)*10;
 b.line(x+10+lean,shY+4,hx,hy,gi);b.blob(hx,hy,4,skin);
 const tx=hx+Math.cos(swordA)*42,ty=hy+Math.sin(swordA)*42;
 b.line(hx,hy,tx,ty,steel);b.line(hx,hy+2,tx,ty+2,[150,168,190]);
 b.blob(hx,hy,3,gold);
 if(recoil>0){for(let k=0;k<5;k++)b.line(sx-2,sy-12+k*7,sx-12,sy-18+k*8,gold);}
}
hero(70,178,4,0,-0.5,8,2,0);          // stance
hero(198,178,12,-1,-2.2,6,-4,0);      // anticipation
hero(326,178,8,1,0.25,-14,16,0);      // action counter-balance
hero(454,178,14,0,-0.7,12,4,1);       // block recoil
P.save(b,__dirname+"/animasi-souls.png");
console.log("animasi-souls.png");
