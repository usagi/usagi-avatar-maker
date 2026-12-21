// Verify pose timing separately from the existing animation and studio clocks.
import test from "node:test";
import assert from "node:assert/strict";
import {Listening,rhythmSeed} from "./sniff-motion.js";

test("a visit leads with the ear and settles, and can be interrupted",()=>{
    const a=new Listening(17,true);
    const at=i=>Array.from({length:i},()=>a.step(1/60)).at(-1);
    const ear=at(12);
    assert(ear.lead>0.6 && ear.face===0);
    assert(at(6).nose>0.25);
    assert(at(54).face>0.7);
    assert.equal(at(106),null);
    const b=new Listening(17,true);
    b.step(0.1);
    b.quiet();
    assert.equal(b.step(30),null);
    for(let i=0;i<30;i++)assert.equal(b.step(0.1),null);
});

test("quiet listening mixes asymmetric ear turns and glances with long rests",()=>{
    const a=new Listening(123);
    let left=false,right=false,glance=false,onlyEar=false,rest=0;
    for(let i=0;i<7200;i++){
        const p=a.step(1/60);
        if(!p){rest++;continue;}
        for(const x of Object.values(p))assert(Number.isFinite(x)&&Math.abs(x)<=1);
        assert(Math.abs(p.face)<=0.24);
        left ||= p.lead<0;
        right ||= p.lead>0;
        glance ||= p.face!==0;
        onlyEar ||= !a.turn && p.lead!==0;
    }
    assert(left&&right&&glance&&onlyEar&&rest>5400);
});

test("the same rabbit keeps its rhythm independent of contact and save date",()=>{
    const rabbit={name:"もち",recipe:{bases:[],pattern:{seed:0}}};
    assert.equal(rhythmSeed(rabbit),rhythmSeed({...rabbit,contact:"a",day:13}));
    assert.notEqual(rhythmSeed(rabbit),rhythmSeed({...rabbit,name:"つきみ"}));
});
