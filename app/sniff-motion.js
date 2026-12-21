// Unprompted listening uses the same neck and ear rig as a call.
// It has its own clock so it can never occupy the explicit gesture slot.
// Shared deterministic timing for both specimens. Values are animation controls.
function nextRandom(clock) {
    clock.seed = (Math.imul(clock.seed,1664525)+1013904223) >>> 0;
    return clock.seed / 4294967296;
}

export class SniffMotion {
    constructor(seed = 1729) {
        this.seed = seed;
        this.phase = 0;
        this.elapsed = 0;
        this.attentive = false;
        this.remaining = 2;
        this.period = 0.72;
        this.amplitude = 0.56;
        this.rest = 0;
        this.lip = 0;
        this.whisker = 0;
    }
    random() { return nextRandom(this); }
    next() {
        if (--this.remaining === 0) {
            this.rest = this.attentive ? 0.35 + this.random()*0.8 : 0.65 + this.random()*1.0;
            this.attentive = !this.attentive;
            this.remaining = this.attentive ? 4 + Math.floor(this.random()*4) : 2 + Math.floor(this.random()*3);
        }
        this.period = this.attentive ? 0.24 + this.random()*0.09 : 0.65 + this.random()*0.39;
        this.amplitude = this.attentive ? 0.35 + this.random()*0.16 : 0.55 + this.random()*0.22;
    }
    step(dt) {
        // Integrate at small time steps so that lip and follicle lag are
        // independent of display refresh, even across a bout boundary.
        while (dt > 0.000001) {
            const h = Math.min(dt, 1/120);
            dt -= h;
            if (this.rest > 0) {
                this.rest = Math.max(0,this.rest-h);
                this.phase = 0;
            } else {
                this.elapsed += h;
                const u = Math.min(1,this.elapsed/this.period);
                const half = u < 0.36 ? u/0.36 : (1-u)/0.64;
                this.phase = this.amplitude * half*half*(3-2*half);
                if (u === 1) {this.elapsed=0; this.next();}
            }
            this.lip += (this.phase-this.lip)*(-Math.expm1(-h/0.038));
            this.whisker += (this.lip-this.whisker)*(-Math.expm1(-h/0.047));
        }
    }
}
const ease = (t, start, end) => {
    const u = Math.min(1, Math.max(0, (t-start)/(end-start)));
    return u*u*(3-2*u);
};

// One stimulus in the animal's coordinate frame. Sample all channels from
// the same clock, including during camera changes and dropped frames.
export function attentionPose(t, side) {
    const release = 1-ease(t, 1.98, 2.85);
    const lead = side*ease(t,0,0.24)*release;
    const face = side*ease(t,0.49,1.02)*release;
    const sniff = (offset) => {
        const starts = [0.23,0.51,0.77,1.06,1.40];
        return starts.reduce((sum,start,i) => {
            const u=(t-offset-start)/(0.23+i*0.008);
            if(u<=0 || u>=1)return sum;
            const v=u<0.34?u/0.34:(1-u)/0.66;
            return sum+(0.52-i*0.046)*v*v*(3-2*v);
        },0);
    };
    return {lead,face,nose:sniff(0),lip:sniff(0.029),whisker:sniff(0.061),
        blend:ease(t,0,0.17)*release};
}

// Derive repeatable timing without storing personality or hashing contact details.
export function rhythmSeed({name,recipe}) {
    let seed = 2166136261;
    for (const c of JSON.stringify([name,recipe.bases,recipe.pattern.seed,recipe.palette])) {
        seed = Math.imul(seed ^ c.charCodeAt(0),16777619);
    }
    return seed >>> 0;
}

export class Listening {
    constructor(seed, greet=false) {
        this.seed=seed;
        this.greet=greet;
        this.elapsed=greet ? 0 : -4-this.random()*3;
        this.turn=true;
        this.side=1;
        this.strength=0.76+0.16*this.random();
    }
    random() { return nextRandom(this); }
    quiet() {
        this.greet=false;
        this.elapsed=-4;
    }
    step(dt) {
        const waiting=this.elapsed<0;
        this.elapsed+=Math.min(dt,0.12);
        if(this.elapsed<0)return null;
        if(this.greet && this.elapsed<2.85) {
            const p=attentionPose(this.elapsed,1);
            p.face*=this.strength;
            p.lead*=this.strength;
            return p;
        }
        if(this.greet || waiting) {
            if(this.greet) {
                this.greet=false;
                this.elapsed=-2-this.random()*2;
                return null;
            }
            this.turn=this.random()<0.55;
            this.side=this.random()<0.5?-1:1;
            this.strength=0.32+this.random()*0.36;
        }
        const t=this.elapsed, end=this.turn?2.3:0.94;
        if(t>=end) {
            this.elapsed=-3.6-this.random()*7;
            return null;
        }
        const release=1-ease(t,end*(this.turn?0.62:0.46),end);
        const lead=this.side*this.strength*ease(t,0,0.19)*release;
        const face=this.turn ? this.side*0.35*this.strength*ease(t,0.31,0.81)*release : 0;
        const nose=this.turn ? 0.48 : 0;
        const sniff=delay=>nose*ease(t,0.18+delay,0.29+delay)*(1-ease(t,0.29+delay,0.52+delay));
        return {lead,face,nose:sniff(0),lip:sniff(0.03),whisker:sniff(0.06),blend:this.turn ? ease(t,0.12,0.24)*(1-ease(t,0.43,0.64)) : 0};
    }
}
