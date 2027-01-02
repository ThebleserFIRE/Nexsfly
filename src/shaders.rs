pub const HEAD: &str = r#"precision highp float;uniform vec2 R,O;uniform float T,D;uniform vec3 A,B,C;
float h(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float h(float x){return h(vec2(x,x*1.37+3.1));}
float n(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+1.),f.x),f.y);}
mat2 r2(float a){float c=cos(a),s=sin(a);return mat2(c,-s,s,c);}
float f(vec2 p){float v=0.,a=.5;for(int i=0;i<4;i++){v+=a*n(p);p=r2(.6)*p*2.03+7.;a*=.5;}return v;}
vec3 pal(float t){t=fract(t)*3.;return t<1.?mix(A,B,smoothstep(0.,1.,t)):t<2.?mix(B,C,smoothstep(0.,1.,t-1.)):mix(C,A,smoothstep(0.,1.,t-2.));}
float star(vec2 p,float s,float k){p*=s;vec2 i=floor(p),q=fract(p)-.5;float r=h(i);q+=(vec2(h(i+3.1),h(i+7.7))-.5)*.7;return step(1.-k,r)*smoothstep(.11,.0,length(q))*(.6+.4*sin(T*2.+r*90.));}
void main(){vec2 g=gl_FragCoord.xy-O,u=g/R,p=(g-.5*R)/R.y;vec4 o=vec4(0,0,0,1);vec3 c=vec3(0);
"#;
pub struct Fx { pub id: &'static str, pub name: &'static str, pub over: bool, pub cat: &'static str, pub src: &'static str }
pub const FXS: &[Fx] = &[
Fx { id: "aurora", name: "Aurora", over: false, cat: "Natura", src: r#"c=A*.05+B*.05*u.y;for(int i=0;i<4;i++){float k=float(i);float y=u.y-.2-.13*k-.3*(n(vec2(p.x*1.5+k*7.,T*.12+k))-.5);float b=exp(-max(y,0.)*5.5)*smoothstep(-.04,.02,y);b*=.45+.55*n(vec2(p.x*16.+k*9.,T*.5));c+=b*pal(k*.27+p.x*.15+T*.02)*(.35+D*.5);}c+=star(p,26.,.18)*.6;"# },
Fx { id: "lava", name: "Lava", over: false, cat: "Astratto", src: r#"float s=0.;for(int i=0;i<9;i++){float k=float(i);vec2 q=vec2(sin(T*(.13+.03*k)+k*2.4)*.8,sin(T*(.17+.02*k)+k*1.7)*.52);s+=(.008+.012*D*h(k+1.))/(dot(p-q,p-q)+.002);}float v=smoothstep(.75,.95,s);c=mix(mix(A*.1,B*.22,u.y),mix(A,C,clamp(s*.28-.1+u.y*.3,0.,1.)),v);c+=A*.35*smoothstep(.2,.8,s)*(1.-v);"# },
Fx { id: "seta", name: "Seta", over: false, cat: "Astratto", src: r#"vec2 q=vec2(f(p*1.5+T*.06),f(p*1.5+5.2-T*.05));float v=f(p*1.4+q*(1.6+D*1.4)+T*.04);c=mix(A*.12,A,smoothstep(.25,.7,v));c=mix(c,B,smoothstep(.4,.75,q.y));c+=C*pow(max(0.,sin(v*22.)),8.)*.28;"# },
Fx { id: "tunnel", name: "Tunnel", over: false, cat: "Geometrico", src: r#"float r=length(p)+.001,a=atan(p.y,p.x)/6.28318;float z=.3/r+T*.4;a+=.06*sin(z*.6);float l1=abs(fract(a*12.)-.5),l2=abs(fract(z*2.)-.5);float w=.012+.03*r;float e=smoothstep(.5-w*2.5,.5,l1)+smoothstep(.5-.09,.5,l2);c=pal(z*.12)*(e*.9+.12*h(floor(vec2(a*12.,z*2.)+.5))*(1.+D))*smoothstep(.02,.45,r);c+=C*.02/r;"# },
Fx { id: "iper", name: "Iperspazio", over: false, cat: "Spazio", src: r#"float r=length(p),a=atan(p.y,p.x);for(int i=0;i<4;i++){float k=float(i);float s=70.+k*40.;float q=a/6.28318*s+k*3.;float id=mod(floor(q),s),w=h(vec2(id,k+2.));float d=fract(w*9.+T*(.12+.25*w));d=d*d*1.4;float L=.03+d*.28;float b=smoothstep(d+.01,d,r)*smoothstep(d-L,d,r);b*=smoothstep(.5,.1,abs(fract(q)-.5))*step(w,.25+D*.6);c+=b*mix(C,vec3(1),.4)*smoothstep(.02,.3,r)*1.5;}c+=A*.14*exp(-r*2.5)+B*.05;"# },
Fx { id: "griglia", name: "Griglia neon", over: false, cat: "Retro", src: r#"float y=p.y+.08;c=mix(B*.5,A*.05,smoothstep(0.,.55,y));if(y<0.){float z=.16/-y;vec2 q=vec2(p.x*z*5.,z*3.+T*1.2);vec2 w=vec2(.02+.02*z,.03+.025*z);vec2 e=smoothstep(.5-w*1.6,vec2(.5),abs(fract(q)-.5));c=A*.06+max(e.x,e.y)*pal(.1+u.x*.3)*exp(-z*.18)*1.3;}else{vec2 q=p-vec2(0,.17);float d=length(q);float m=smoothstep(.232,.226,d)*step(.0,sin(q.y*95.-T*1.5)+.9+q.y*7.);c=mix(c,mix(A,C,smoothstep(-.2,.22,q.y)),m);c+=A*.25*exp(-max(d-.22,0.)*7.)*(1.-m);c+=star(p,24.,.1+D*.15)*(1.-m);}c+=C*.3*exp(-abs(y)*60.);"# },
Fx { id: "onde", name: "Onde", over: false, cat: "Natura", src: r#"c=mix(B*.5,A*.1,u.y);for(int i=0;i<7;i++){float k=float(i);float y=.3-k*.115+sin(p.x*(1.6+k*.35)+T*(.35+k*.07)+k*1.9)*(.04+.07*D)+sin(p.x*3.7-T*.3+k)*.02;float m=smoothstep(.004,-.004,p.y-y);vec3 w=mix(mix(C,A,k/6.),B*.3,k/7.5);c=mix(c,w*(.75+.35*smoothstep(-.2,0.,p.y-y)),m);}"# },
Fx { id: "plasma", name: "Plasma", over: false, cat: "Astratto", src: r#"vec2 q=p*(2.+D*3.);float v=sin(q.x*1.6+T*.7)+sin(q.y*2.1-T*.5)+sin((q.x+q.y)*1.3+T*.4)+sin(length(q+vec2(sin(T*.3),cos(T*.25)))*3.-T);c=pal(v*.14+T*.02)*(.55+.35*sin(v*1.8));"# },
Fx { id: "galassia", name: "Galassia", over: false, cat: "Spazio", src: r#"vec2 q=r2(.35)*p;q.y*=1.9;float r=length(q)+.02,a=atan(q.y,q.x);float w=.5+.5*cos(2.*a+log(r)*5.5+T*.28);float d=pow(w,2.)*exp(-r*2.3)*(.5+n(r2(-T*.1)*q*9.));c=mix(A,C,exp(-r*5.))*d*1.5+B*exp(-r*3.)*.25+mix(C,vec3(1),.5)*.022/(r*r+.02)*.35;c+=(star(p,38.,.25)+star(p+3.,20.,.12))*(.3+D*.7);"# },
Fx { id: "caleido", name: "Caleidoscopio", over: false, cat: "Geometrico", src: r#"float r=length(p),a=atan(p.y,p.x)+T*.06;float s=6.28318/8.;a=abs(mod(a,s)-s*.5);vec2 q=r*vec2(cos(a),sin(a));q=q*(2.5+D*2.)-vec2(T*.12,0);float v=f(q+f(q*1.7+T*.1)*1.5);c=pal(v*1.3+r*.5)*smoothstep(.2,.65,v)*1.1;c+=C*smoothstep(.03,.0,abs(fract(v*6.)-.5))*.35;"# },
Fx { id: "nebulosa", name: "Nebulosa", over: false, cat: "Spazio", src: r#"vec2 q=p*1.3+vec2(T*.015,0);float a=f(q*1.6+f(q*2.+T*.02)*1.3),b=f(q*2.3+9.-T*.015);c=A*pow(a,2.2)*2.4*D+B*pow(b,2.5)*2.2+C*pow(a*b,2.)*3.;c*=.8;c+=star(p,30.,.25)+star(p+5.,14.,.1)*1.2;"# },
Fx { id: "inchiostro", name: "Inchiostro", over: false, cat: "Astratto", src: r#"vec2 q=p*(1.6+D*1.2);for(int i=1;i<6;i++){float k=float(i);q+=.55/k*sin(k*q.yx*1.9+T*.28+k*vec2(.7,1.3));}float v=.5+.5*sin(q.x+q.y);c=mix(A*.15,A,v);c=mix(c,C,pow(.5+.5*sin(q.x*1.7),6.)*.8);c=mix(c,B*.5,pow(.5+.5*cos(q.y*1.5),4.)*.7);"# },
Fx { id: "esagoni", name: "Esagoni", over: false, cat: "Geometrico", src: r#"vec2 q=p*(6.+D*7.);vec2 s=vec2(1.,1.732);vec2 a=mod(q,s)-s*.5,b=mod(q-s*.5,s)-s*.5;vec2 m=dot(a,a)<dot(b,b)?a:b;vec2 id=q-m;vec2 e=abs(m);float d=max(dot(e,normalize(s)),e.x);float w=n(id*.35+T*.25);c=pal(w*.9+T*.02)*smoothstep(.49,.44,d)*(.06+pow(w,2.5)*1.25);c+=A*.25*smoothstep(.44,.5,d)*w;"# },
Fx { id: "codice", name: "Codice", over: false, cat: "Retro", src: r#"vec2 q=vec2(u.x*R.x/R.y,u.y)*(26.+D*16.);q.x*=1.3;float x=floor(q.x);float w=h(x+.5);float y=fract(-u.y*.7*(1.+w)-T*(.08+.16*w)+w*9.);vec2 id=floor(q);vec2 z=floor(fract(q)*vec2(5.,6.));float gl=step(.5,h(id*3.1+z+floor(T*2.*h(id))*.7))*step(z.x,3.5)*step(.5,z.y);float b=pow(1.-y,5.);c=gl*(pal(x*.01+.1)*b*1.3+vec3(.8)*smoothstep(.04,.0,y))+A*.03;"# },
Fx { id: "blocchi", name: "Blocchi", over: false, cat: "Geometrico", src: r#"float s=12.+D*12.;vec2 q=p*s+vec2(T*.5,0.);vec2 id=floor(q),l=fract(q);float v=f(id*.13+vec2(0,T*.05));float e=floor(v*9.)/9.;c=mix(mix(B*.3,A,smoothstep(.25,.6,e)),C,smoothstep(.55,.8,e));c*=.88+.16*h(id);c*=1.+.28*step(.88,l.y)-.3*step(l.y,.1)+.14*step(l.x,.1)-.18*step(.9,l.x);"# },
Fx { id: "anelli", name: "Gocce", over: false, cat: "Natura", src: r#"float s=0.;for(int i=0;i<9;i++){float k=float(i);float t=T*.28+k*.37;float id=floor(t),w=fract(t);vec2 q=(vec2(h(vec2(id,k)),h(vec2(k+4.,id)))-.5)*vec2(1.9,1.1);float d=length(p-q)-w*.9;s+=sin(d*70.)*exp(-abs(d)*16.)*(1.-w)*smoothstep(0.,.1,w);}c=mix(A*.28,B*.3,u.y)+C*max(0.,s)*(.35+D*.5)-A*.15*max(0.,-s);"# },
Fx { id: "pioggia", name: "Pioggia", over: true, cat: "Effetti", src: r#"float a=0.;for(int i=0;i<3;i++){float k=float(i);vec2 q=r2(.1)*p;q.x*=45.+k*35.;float id=floor(q.x),w=h(vec2(id,k));float y=fract(q.y*(.8+k*.3)+T*(1.3+w*.8)+w*13.);a+=smoothstep(.0,.02,y)*smoothstep(.16,.02,y)*smoothstep(.5,.15,abs(fract(q.x)-.5))*step(w,.2+D*.5)*(.5-k*.12);}o=vec4(mix(C,vec3(1),.6)*a,a);"# },
Fx { id: "neve", name: "Neve", over: true, cat: "Effetti", src: r#"float a=0.;for(int i=0;i<6;i++){float k=float(i);vec2 q=p*(3.+k*2.2);q.y+=T*(.45+k*.12);q.x+=sin(T*.4+k*2.+q.y*.6)*.35+k*5.;vec2 id=floor(q),l=fract(q)-.5;float w=h(id+k);l+=(vec2(w,h(id+9.))-.5)*.6;a+=smoothstep(.1,.01,length(l))*step(w,.2+D*.6)*(1.-k*.11);}a=min(a,1.);o=vec4(vec3(a),a);"# },
Fx { id: "lucciole", name: "Lucciole", over: true, cat: "Effetti", src: r#"for(int i=0;i<28;i++){float k=float(i);if(k>6.+D*22.)break;vec2 q=vec2(sin(T*.11*(1.+h(k))+k*4.1)*.95,sin(T*.16*(1.+h(k+5.))+k*2.3)*.48);float d=length(p-q);c+=mix(C,vec3(1,.9,.5),.5)*.00045/(d*d+.00008)*(.5+.5*sin(T*1.3+k*5.))*.5;}c=min(c,1.);o=vec4(c,max(c.r,max(c.g,c.b))*.6);"# },
Fx { id: "braci", name: "Braci", over: true, cat: "Effetti", src: r#"for(int i=0;i<5;i++){float k=float(i);vec2 q=p*(4.+k*2.);q.y-=T*(.8+k*.22);q.x+=sin(T*.6+q.y*.9+k)*.4+k*3.;vec2 id=floor(q),l=fract(q)-.5;float w=h(id+k*2.);l+=(vec2(w,h(id+4.))-.5)*.7;float b=smoothstep(.07,.0,length(l))+.25*smoothstep(.3,.0,length(l));c+=mix(vec3(1,.35,.08),C,.25)*b*step(w,.12+D*.4)*(.6+.4*sin(T*5.+w*50.));}c*=smoothstep(1.05,.1,u.y);c+=vec3(.5,.14,.02)*.4*pow(1.-u.y,4.);o=vec4(min(c,1.),max(c.r,0.)*.5);"# },
Fx { id: "bokeh", name: "Bokeh", over: true, cat: "Effetti", src: r#"float a=0.;for(int i=0;i<18;i++){float k=float(i);if(k>4.+D*14.)break;vec2 q=vec2((h(k)-.5)*2.+sin(T*.1+k)*.12,(h(k+20.)-.5)*1.1+sin(T*.13+k*2.)*.07);float z=.05+.1*h(k+40.);float d=length(p-q);float m=smoothstep(z,z-.012,d)*(.35+.65*smoothstep(z*.6,z,d))*(.18+.16*sin(T*.5+k*3.));c+=pal(h(k+7.))*m;a+=m;}o=vec4(c,min(a*.6,1.));"# },
Fx { id: "cadenti", name: "Stelle cadenti", over: true, cat: "Effetti", src: r#"float a=(star(p,28.,.2)+star(p+4.,15.,.1))*.8;for(int i=0;i<4;i++){float k=float(i);float t=T*.22+k*.27;float id=floor(t),w=fract(t)*2.6;vec2 s=vec2(h(vec2(id,k))*2.2-.7,.55);vec2 d=normalize(vec2(-1.,-.55));vec2 q=p-(s+d*w*1.1);float x=dot(q,-d),y=abs(dot(q,vec2(d.y,-d.x)));a+=step(0.,x)*smoothstep(.35,.0,x)*smoothstep(.0035,.0,y)*step(w,1.3)*step(k,D*4.);}a=min(a,1.);o=vec4(mix(C,vec3(1),.7)*a,a);"# },
Fx { id: "bolle", name: "Bolle", over: true, cat: "Effetti", src: r#"float a=0.;for(int i=0;i<4;i++){float k=float(i);vec2 q=p*(2.2+k*1.6);q.y-=T*(.22+k*.09);q.x+=sin(T*.5+q.y+k)*.15+k*4.;vec2 id=floor(q),l=fract(q)-.5;float w=h(id+k*3.);l+=(vec2(w,h(id+2.))-.5)*.35;float z=.1+.17*h(id+6.);float d=length(l);float m=(smoothstep(z,z-.02,d)*(.1+.75*smoothstep(z*.72,z,d))+.8*smoothstep(z*.2,.0,length(l-vec2(-.35,.35)*z)))*step(w,.2+D*.45);c+=mix(C,vec3(1),.45)*m*.7;a+=m*.5;}o=vec4(min(c,1.),min(a,1.));"# },
Fx { id: "coriandoli", name: "Coriandoli", over: true, cat: "Effetti", src: r#"float a=0.;for(int i=0;i<5;i++){float k=float(i);vec2 q=p*(4.+k*1.7);q.y+=T*(.9+k*.2);q.x+=sin(T*.7+k)*.25+k*6.;vec2 id=floor(q),l=fract(q)-.5;float w=h(id+k);l+=(vec2(w,h(id+8.))-.5)*.5;l=r2(T*(1.+w)*1.5+w*9.)*l;l.y/=.25+.75*abs(cos(T*2.5*(.5+w)+w*20.));float m=step(abs(l.x),.06)*step(abs(l.y),.1)*step(w,.15+D*.5);c=mix(c,mix(pal(h(id+3.)),vec3(1),.25),m);a=max(a,m);}o=vec4(c*a,a);"# },
Fx { id: "nebbia", name: "Nebbia", over: true, cat: "Effetti", src: r#"float v=f(vec2(p.x*1.3+T*.07,p.y*2.6)+f(p*2.+T*.05));float a=smoothstep(.3,.8,v)*smoothstep(.95,.05,u.y)*(.35+D*.6);o=vec4(mix(C,vec3(1),.5)*a*.8,a);"# },
Fx { id: "petali", name: "Petali", over: true, cat: "Effetti", src: r#"float a=0.;for(int i=0;i<5;i++){float k=float(i);vec2 q=p*(3.+k*1.5);q.y+=T*(.3+k*.07);q.x-=T*(.22+k*.05)+sin(T*.6+q.y+k)*.3-k*4.;vec2 id=floor(q),l=fract(q)-.5;float w=h(id+k*5.);l+=(vec2(w,h(id+1.))-.5)*.45;l=r2(w*6.3+T*.7*(w-.3))*l;l.y/=.35+.3*sin(T*1.2+w*30.)+.3;float d=length(vec2(l.x*.62+l.y*l.y*3.,l.y));float m=smoothstep(.1,.085,d)*step(w,.15+D*.45);c=mix(c,mix(vec3(1,.62,.74),C,.3)*(.8+2.*l.x),m);a=max(a,m*.92);}o=vec4(c*a,a);"# },
Fx { id: "raggi", name: "Raggi di luce", over: true, cat: "Effetti", src: r#"vec2 q=p-vec2(-.55,.75);float a=atan(q.x,-q.y),r=length(q);float v=n(vec2(a*9.,T*.16))*.6+n(vec2(a*23.+5.,T*.24))*.4;v=smoothstep(.38,.9,v)*exp(-r*.85)*(.5+D*.9);v+=.3*exp(-r*3.);c=mix(C,vec3(1,.95,.8),.45)*v;o=vec4(min(c,1.),v*.35);"# },
Fx { id: "barre", name: "Barre", over: true, cat: "Effetti", src: r#"float N=36.+floor(D*50.);float x=u.x*N,id=floor(x);float e=abs(id/N-.5)*2.;float v=(n(vec2(id*.33,T*1.6))*.55+n(vec2(id*.9+9.,T*3.2))*.45);v=.02+pow(v,1.8)*.5*(1.1-e*.6);float a=step(u.y,v)*smoothstep(.5,.34,abs(fract(x)-.5))*(.35+.55*u.y/v);o=vec4(mix(A,C,u.y/v)*a,a*.9);"# },
Fx { id: "marenotte", name: "Mare di notte", over: false, cat: "Natura", src: r#"float e=1.5/R.y,y=p.y+.05;vec2 m=vec2(.3,.24);float d=length(p-m);
vec3 K=mix(vec3(.02,.04,.09),B,.5);
float k=smoothstep(.4,.85,f(vec2(p.x*1.3-T*.012,p.y*4.5+3.)+.6*n(p*3.+T*.02)));
c=mix(K*.9+A*.2,K*.25,smoothstep(0.,.5,y));
c+=star(p,75.,.2)*C*.6*(1.-k)*smoothstep(.0,.2,y);
c+=mix(C,A,.4)*.014/(d*d*2.5+.03);
c+=k*mix(A,C,.5)*(.05+.5*exp(-d*5.));
c=mix(c,mix(C,vec3(1),.5)*(.7+.3*n((p-m)*38.)),smoothstep(.055+e,.055-e,d)*(1.-k*.45));
if(y<0.){float v=-y,L=log(v+.035);vec2 q=vec2(p.x/(v+.07),L*9.);
float w=n(vec2(q.x*2.6+q.y*.4,q.y*1.5+T*.35))*.34+n(vec2(q.x*5.-q.y*.7,q.y*3.1+T*.6+2.))*.34+n(vec2(q.x*10.+q.y-T*.2,q.y*6.5+T*.9))*.32;
w=mix(.5,w,smoothstep(.0,.05,v));
vec3 s=mix(K*.3,K*.8+A*.16,smoothstep(.22,.86,w));s=mix(K*.8+A*.22,s,smoothstep(0.,.16,v));
float G=(p.x-m.x)/(.04+v*.42);G=exp(-G*G);
s+=mix(C,vec3(1),.25)*smoothstep(.66-.24*G,.8-.2*G,w)*G*(.45+D*.9);s+=mix(A,C,.5)*G*.1;
c=mix(c,s,smoothstep(0.,e*2.,v));}
c+=(h(g)-.5)/170.;"# },
Fx { id: "nuvole", name: "Mare di nuvole", over: false, cat: "Natura", src: r#"#define nuvoleL(q) (abs(n(q)*2.-1.)*.55+abs(n((q)*2.1+5.)*2.-1.)*.28)
#define nuvoleH(q) (abs(n((q)*4.4+9.)*2.-1.)*.16+abs(n((q)*9.+2.)*2.-1.)*.09)
vec2 s=vec2(-.34,.1);float d=length(p-s);
c=mix(mix(C,A,.45)*.8,mix(B,A,.15)*.5,smoothstep(-.05,.5,p.y));
c+=mix(C,A,.3)*(.34*exp(-d*3.2)+.0035/(d*d+.006));
vec2 l=(s-p)/(d+.15);
for(int i=0;i<4;i++){float k=float(i),S=4.6-k*.95;
vec2 q=r2(.5)*vec2(p.x*S+T*(.012+.014*k)+k*11.,p.y*S*1.25+k*5.-T*.004);
float b=.12-k*.155,a=nuvoleL(q),j=nuvoleH(q),v=a+j+(b-p.y)*(5.-k*.5)-.28;
float w=nuvoleL(q+r2(.5)*l*.16)+j*.35;
float t=clamp((a+j-w)*2.1+.3,0.,1.),m=smoothstep(0.,.09,v),z=smoothstep(0.,1.3,v);
vec3 hi=mix(C,A,.15+.16*k)*(1.-k*.12),lo=mix(mix(B,A,.3)*.62,B*.24,k/3.);
vec3 w3=mix(lo,hi,t*t*(.95-z*.55)*(.6+.5*D));
w3+=mix(C,A,.3)*(1.-smoothstep(0.,.3,v))*exp(-d*1.6)*.55;
w3=mix(w3,mix(A,B,.5)*.5,.35*z*(1.-k/3.));
c=mix(c,w3,m);}
c*=.88;c+=(h(g)-.5)/170.;
#undef nuvoleL
#undef nuvoleH
"# },
Fx { id: "monti", name: "Monti e nebbia", over: false, cat: "Natura", src: r#"float e=1.5/R.y;vec2 s=vec2(.36,.27);float d=length(p-s);
vec3 F=mix(C,A,.42)*.76;
c=mix(F,mix(B,A,.3)*.5,smoothstep(.02,.52,p.y));
c+=C*(.28*exp(-d*3.5)+.5*smoothstep(.05,.044,d));
for(int i=0;i<5;i++){float k=float(i),t=k*.25;
float x=p.x*(1.9+k*.3)+k*17.3+T*.0035*(1.+k*k*.8);
float y=.19-k*.15+(f(vec2(x,k*4.7))-.45)*(.75-k*.07);
y+=t*t*.012*abs(fract(x*19.+sin(x*7.))-.5)*(1.+sin(x*31.));
float v=y-p.y,a=smoothstep(-e,e,v);
vec3 w=mix(mix(A,B,.55)*.5+F*.22,B*.09+A*.02,smoothstep(0.,1.,t));
w+=C*.16*(1.-t)*exp(-v*26.);
float m=smoothstep(.0,.3-.1*t,v)*(.5+1.1*n(vec2(p.x*1.5-T*(.05+.03*k)-k*3.,p.y*6.+k*5.+T*.01)))*(.45+D*.65);
c=mix(c,mix(w,F*(.85-.5*t),clamp(m,0.,1.)*(1.-.35*t)),a);}
c+=(h(g)-.5)/170.;"# },
Fx { id: "camino", name: "Camino", over: false, cat: "Natura", src: r#"vec2 q=vec2(p.x,p.y+.5);float e=1.5/R.y;
vec3 F=A*(.72+.55*A),G=mix(C,A,.12);
float L=.9+.1*sin(T*1.3)*sin(T*.83+1.);
c=(F*.5*exp(-length(vec2(p.x*.9,q.y-.12))*2.3)+B*.05)*L;
float Z=0.;
for(int i=0;i<3;i++){float k=float(i);
float x=p.x+(n(vec2(p.x*2.6+k*9.,q.y*2.6-T*(.7+.2*k)))-.5)*.5*q.y;
float v=f(vec2(x*(4.6+k*1.9)+k*5.3,q.y*(1.9+k*.6)-T*(.8+k*.3)));
float b=v*1.8-q.y*(1.75-D)-x*x*1.15+.03-k*.05;
float m=smoothstep(.28,.85,b);Z=max(Z,m);
c+=(mix(F*.75,G,smoothstep(.65,1.35,b))*m)*(.8-.12*k);}
for(int i=0;i<3;i++){float k=float(i);
vec2 a=i==0?vec2(-.62,.035):i==1?vec2(.66,.03):vec2(-.34,.125),b=i==0?vec2(.3,.075):i==1?vec2(-.2,.09):vec2(.36,.15);
vec2 w=b-a,r=q-a;float t=clamp(dot(r,w)/dot(w,w),0.,1.);r-=w*t;
float X=dot(q-a,normalize(w)),y=r.y/.055,d=length(r)-.05-.008*n(vec2(X*14.,k));
float z=n(vec2(X*34.+k*5.,y*5.))*.6+n(vec2(X*90.,y*13.))*.4,j=n(vec2(X*17.+k*7.,y*2.3+k))*.72+z*.28;
vec3 W=B*.05+F*.05*z+F*(.5*smoothstep(.1,1.1,y)+.05)*(.4+z*.8);
W+=mix(F,G,.35)*pow(smoothstep(.15,.0,abs(j-.5)),2.)*(.42+.3*sin(T*.7+X*8.+k*2.))*(.9-.4*y);
c=mix(c,W,smoothstep(e,-e,d)*.96);}
for(int i=0;i<2;i++){float k=float(i);vec2 w=p*(5.+k*3.);w.y-=T*(.55+k*.2);w.x+=sin(T*.5+w.y*.8+k)*.4+k*3.;
vec2 I=floor(w),l=fract(w)-.5;float r=h(I+k*2.);l+=(vec2(r,h(I+4.))-.5)*.7;
c+=mix(F,G,.4)*smoothstep(.055,.0,length(l))*step(r,.16)*smoothstep(1.,.3,q.y)*smoothstep(.95,.3,abs(p.x)*1.3);}
c=1.-exp(-c*1.5);c+=(h(g)-.5)/170.;"# },
Fx { id: "fondale", name: "Fondale marino", over: false, cat: "Natura", src: r#"float e=1.5/R.y;vec3 S=mix(C,A,.45),K=mix(B,A,.3);
c=mix(K*.3,mix(A,C,.25)*.72,pow(u.y,1.8));
vec2 q=p-vec2(.18,.95);float a=q.x/-q.y,r=length(q);
float v=n(vec2(a*9.+T*.05,T*.13))*.55+n(vec2(a*21.-T*.06,T*.19+4.))*.45;
c+=S*smoothstep(.42,.85,v)*exp(-r*1.5)*(.9+D*1.3);
c+=S*.4*exp(-length(q*vec2(1.,1.4)-vec2(0,-.5))*3.5);
float j=.16*n(vec2(p.x*2.+7.,2.))+.05*n(vec2(p.x*7.,4.))-.27;c=mix(c,mix(K*.3,A*.35,.4),smoothstep(.02,-.02,p.y-j)*.5);
float y=-.25+.05*n(vec2(p.x*2.4,1.))-p.y;
if(y>-e){float z=.34/(y+.16);vec2 w=vec2(p.x*z*2.6,z*3.4);
vec2 m=vec2(n(w+T*.12),n(w+9.-T*.1))*1.1;
float b=1.-abs(n(w*1.5+m+T*.05)-n(w*1.7-m.yx+4.-T*.06));b=pow(b,9.);
vec3 s=mix(K*.34,mix(A,C,.35)*.5,smoothstep(.0,.3,y)*.5+.25);s*=.75+.5*n(w*vec2(3.,7.));
s+=S*b*(.35+D*.5)*exp(-abs(p.x-.1)*1.);
c=mix(c,s,smoothstep(-e,e,y)*smoothstep(-.02,.09,y)+smoothstep(-e,e,y)*.35*(1.-smoothstep(-.02,.09,y)));}
for(int i=0;i<12;i++){float k=float(i),s=i<7?-1.:1.,r=fract(k*.618+.13),H=.2+.62*r*(s<0.?1.:.75),x=s*(.98-.06*mod(k*3.,7.)-.03*r);
float t=(p.y+.53)/H,X=x-s*.06*t*t+(sin(t*2.6-T*.5+k*1.7)*.045+sin(t*5.5-T*.8+k)*.014)*t;
float w=(.009+.012*r)*sqrt(max(1.-t,0.))*(.8+.2*sin(t*17.-T*.6+k));
c=mix(c,mix(K*.1,mix(A,C,.3)*(.3+.3*r),t*t)*(1.+.35*sign(p.x-X)*t),smoothstep(e,-e,abs(p.x-X)-w)*step(t,1.)*.95);}
for(int i=0;i<2;i++){float k=float(i);vec2 w=p*(7.+k*5.)+vec2(sin(T*.13+k)*.8+T*.05,-T*.09)+k*7.;vec2 I=floor(w),l=fract(w)-.5;float b=h(I);l+=(vec2(b,h(I+4.))-.5)*.7;
c+=S*smoothstep(.07,.0,length(l))*step(b,.3)*.35;}
c+=(h(g)-.5)/170.;"# },
Fx { id: "deserto", name: "Dune del deserto", over: false, cat: "Natura", src: r#"float e=1.5/R.y;vec2 s=vec2(-.42,.25);float d=length(p-s);
vec3 N=mix(vec3(.95,.66,.38),mix(A,C,.35),.6);
c=mix(mix(C,A,.35)*.85,mix(B,A,.2)*.6,smoothstep(.0,.55,p.y));
c+=C*(.3*exp(-d*3.)+.55*smoothstep(.066,.06,d));
for(int i=0;i<4;i++){float k=float(i),t=k/3.,S=1.9-k*.38;
float x=p.x*S+k*3.37+.35+T*.002*(1.+k);x+=.32*sin(x*2.1+k);
float j=fract(x),q=1.-abs(j-.5)*2.;
float H=(.1+.045*k)*(.35+.8*n(vec2(x*.8,k*5.))),y=.07-k*.15+H*(q*q*(1.55-.55*q))+.02*sin(x*3.+k);
float v=y-p.y,a=smoothstep(-e,e,v);
float X=fract(x-v*S*(.55+.25*sin(k*2.))+.05*sin(v*26.+k*2.)*smoothstep(0.,.1,v));
float b=smoothstep(.5-e*S,.5+e*S,X)*(1.-smoothstep(.58,1.,X));
float l=.5+.5*smoothstep(0.,.5,X)*step(X,.5);l=mix(l,.5,smoothstep(.5,1.,X));
vec3 w=mix(N*(.55+.5*l),B*.26+A*.06,b*.9);
float r=sin(p.y*(150.-60.*t)+x*26.+9.*n(vec2(x*6.,p.y*9.)));
w*=1.+(.03+.1*D)*r*smoothstep(.0,.06,v)*t*(1.-b*.5);
w*=mix(1.,.72,smoothstep(.0,.4,v)*t);
w=mix(w,mix(C,A,.35)*.8,(1.-t)*.55);
w+=C*.3*exp(-v*90.)*(1.-b);
c=mix(c,w,a);
if(i>1)c+=N*n(vec2(p.x*8.-T*.8-k,p.y*24.+k*4.))*exp(-abs(v+.012)*38.)*q*q*(.02+D*.95)*t;}
c*=.75;c+=(h(g)-.5)/170.;"# },
Fx { id: "foresta", name: "Foresta", over: false, cat: "Natura", src: r#"vec2 s=vec2(.1,.08);float d=length((p-s)*vec2(.75,1.));
vec3 F=mix(C,A,.35);
c=mix(mix(A,B,.5)*.5,F*.92,exp(-d*2.4));
for(int i=0;i<4;i++){float k=float(i),t=k/3.,S=10.5*pow(.54,k),e=1.3*S/R.y+.01*(1.-t);
float x=p.x*S+k*7.7+T*.012*(1.+k*.4);
float G=-.2-.09*k+.017*sin(x*2.1+k*3.)+.014*sin(x*3.7+k)+.022+.006*sin(x*9.+k+2.*sin(x*3.7))+.007;
x+=.06*sin(p.y*3.+k*2.+x*.8);
float I=floor(x),r=h(vec2(I,k)),r1=h(vec2(I+5.,k+1.)),l=x-I-.5+(r-.5)*.42+(r1-.5)*.16*p.y;
float w=(.035+.075*r1)*(1.-.45*p.y)+.05*exp(-max(p.y-G,0.)*16.);
float m=smoothstep(w+e,w-e,abs(l))*step(r,.78);
float j=p.y*(3.2+r)+r*9.,z=(fract(j)-.5)*.5-abs(l)*(.35+.5*r1);
m=max(m,smoothstep(.02+e*.5,.0,abs(z))*smoothstep(.42,.08,abs(l))*step(.5,fract((floor(j)+I*3.7+r)*.618))*smoothstep(-.02,.15,p.y)*step(r,.78));
m=max(m,smoothstep(e*.1+.004,-.004,p.y-G));
vec3 W=mix(mix(A,B,.5)*.42+F*.34,B*.08+A*.02,pow(t,.6));
float q=.5;if(i>1)q=n(vec2(l*40.+I*9.,p.y*5.*(1.+k*.2)));
W*=1.+(.4*q-.2)*step(G,p.y);W+=F*.2*(1.-.5*t)*smoothstep(w*.1,w,l*sign(s.x-p.x))*step(abs(l),w+e)*step(G,p.y);
c=mix(c,W,m);
float v=n(vec2(p.x*1.8-T*.06*(1.+k*.3)+k*5.,p.y*4.+k*4.+T*.02));
c=mix(c,F*(.8-.35*t),clamp((1.-t*.75)*(.1+.35*D)*(.2+v)*smoothstep(.45,-.25,p.y),0.,1.));}
c=mix(c,B*.07+A*.02,smoothstep(.16,.62,p.y+.3*(n(vec2(p.x*4.+T*.01,p.y*5.))*.9)-.12)*.85);
vec2 q=p-vec2(.35,.85);float a=q.x/-q.y;
c+=F*smoothstep(.4,.95,n(vec2(a*6.,T*.07))*.65+n(vec2(a*14.,T*.1+3.))*.35)*exp(-length(q)*1.5)*(.3+D*.7);
c*=.92;c+=(h(g)-.5)/170.;"# },
Fx { id: "lago", name: "Lago calmo", over: false, cat: "Natura", src: r#"float e=1.5/R.y,y=p.y+.06,v=max(-y,0.);
vec2 q=vec2(p.x,abs(y));
float w=(n(vec2(p.x*5./(v+.25),log(v+.03)*13.+T*.3))*.5+n(vec2(p.x*11./(v+.25)+4.,log(v+.03)*29.+T*.5))*.5-.5)*smoothstep(0.,.12,v);
float z=smoothstep(.52,.75,n(vec2(p.x*.9+T*.02,log(v+.05)*3.5-T*.03)))*step(y,0.);
q.y*=1.+.12*step(y,0.);q+=vec2(w*.02,w*(.012+.1*D));
vec2 s=vec2(.2,.13);float d=length(q-s);
c=mix(mix(C,A,.4)*.9,mix(B,A,.22)*.55,smoothstep(.0,.52,q.y));
float k=n(q*3.+5.);k=f(vec2(q.x*1.6+q.y*2.5+k*.5+T*.01,q.y*7.-q.x*.8+k*.8));
k=smoothstep(.4,.78,k);c=mix(c,mix(C,A,.3+q.y)*.95,k*.7);
c+=C*.45*exp(-d*4.);
float a=.05+.42*f(vec2(q.x*2.3+3.,1.))*(.5+.6*smoothstep(-.1,.9,abs(q.x-.15)));
c=mix(c,mix(mix(A,B,.6)*.55,mix(C,A,.4)*.72,smoothstep(.16,.0,q.y)*.75),smoothstep(-e,e,a-q.y));
a=.02+.16*n(vec2(q.x*2.+8.,3.))*smoothstep(-.1,.8,abs(q.x-.1));
c=mix(c,mix(B*.42+A*.1,mix(C,A,.5)*.55,smoothstep(.09,.0,q.y)*.5),smoothstep(-e,e,a-q.y));
for(int i=0;i<2;i++){float j=float(i),S=34.-j*12.,x=q.x*S+j*5.3,I=floor(x),r=h(I+j*7.);
float H=(.025+.06*r)*(.35+1.1*smoothstep(.1,.85,abs(q.x+.12-j*.2)))*(1.+j*.5),t=q.y/H;
float l=abs(x-I-.5+(r-.5)*.3),b=(.36*(1.-t))*(.62+.38*fract(-t*6.));
c=mix(c,B*(.17-.06*j)+A*.03,max(smoothstep(b+.07,b-.07,l)*step(t,1.),smoothstep(e,-e,q.y-.012-.01*j)));}
c=mix(c,mix(C,A,.3)*.75,exp(-abs(y)*(52.-30.*D))*(.15+.45*D));
if(y<0.){c*=.8-.25*smoothstep(0.,.5,v);c=mix(c,mix(C,A,.3)*.7,z*.13);c+=C*(.1+.45*D)*smoothstep(.08,.3,w)*exp(-abs(p.x-s.x)*5.);}
c*=.9;c+=(h(g)-.5)/170.;"# },
Fx { id: "temporale", name: "Temporale", over: false, cat: "Natura", src: r#"#define temporaleV(q) (abs(n(q)*2.-1.)*.5+abs(n((q)*2.1+5.)*2.-1.)*.28)
#define temporaleH(q) (abs(n((q)*4.4+9.)*2.-1.)*.16+abs(n((q)*9.3+2.)*2.-1.)*.09)
float e=1.5/R.y,y=p.y+.33;
vec3 K=mix(vec3(.05,.06,.12),B,.55),S=mix(A,C,.3);
c=mix(S*.5,K*.3,smoothstep(-.02,.42,y));
c+=star(p,66.,.2)*C*.5*smoothstep(.2,.5,y)+star(p+4.,110.,.25)*C*.35*smoothstep(.2,.5,y);
c=mix(c,K*.55+S*.1,smoothstep(.45,.8,f(vec2(p.x*1.4+T*.006,p.y*7.)))*.45);
float s=.16+.03*sin(T*.01),z=p.x-s,E=0.;vec2 x=vec2(0);
for(int i=0;i<3;i++){float k=float(i),t=T*(.1+.021*k)+k*.37,I=floor(t),r=fract(t);
vec2 X=vec2(s+(h(vec2(I,k))-.5)*(.34+.3*k),-.12+.42*h(vec2(k+3.,I)))-p;
float a=smoothstep(0.,.3,r)*smoothstep(.95,.3,r)*(.78+.22*sin(T*3.1+k*2.))*exp(-dot(X*X,vec2(17.,20.)));
E+=a;x+=X*a;}
c+=S*E*.22;
float j=n(vec2((z+y*.18)*15.-T*.1,y*1.5+T*.35))*.6+n(vec2((z+y*.18)*38.,y*2.+T*.6))*.4;
c=mix(c,K*.4+S*(.05+.25*E),smoothstep(.27,.1,abs(z+.03+y*.18))*(.45+.75*j)*smoothstep(.2,.1,y)*.85);
for(int i=0;i<2;i++){float k=float(i),Z=i==0?1.:0.;
vec2 q=r2(.5)*vec2(p.x*(5.-k*1.6)+k*7.-T*.006,p.y*(5.6+k*.6)-T*.008*Z+k*3.);
float w=.25+.035*sin(y*15.+1.)+.3*smoothstep(.5,.7,y)+.16*smoothstep(.36,.1,y);
float G=i==0?min((w-abs(z+.05*sin(y*6.)))*5.,(.75-y)*9.)-5.*smoothstep(.15,.06,y):(.16+.07*sin(p.x*3.+1.)-.05*abs(z)-abs(y-.17))*9.-.9;
float v=temporaleV(q),H=temporaleH(q),W1=temporaleV(q+r2(.5)*(vec2(-.16,.12)*Z+vec2(0,-.1)*(1.-Z)+x*.9))+H*.4;
float X=G+(v+H)*(1.25+.25*k)-.45-.17*k,m=smoothstep(0.,.14,X),l=clamp((v+H-W1)*1.9+.34,0.,1.);
vec3 W=mix(K*.24,mix(K,S,.5)*.72,l*l*(.5+.7*y)*(Z*.8+.2));
W+=S*.3*(1.-smoothstep(0.,.5,X))*(.35+.5*Z);
W+=mix(C,S,.35)*E*(.2+1.15*l)*(.5+D*1.)*(.35+.65*Z);
c=mix(c,W,m*.97);}
float H=.016*n(vec2(p.x*3.,2.))+.01*n(vec2(p.x*19.,5.)),v=H-y+.02;
float q=n(vec2(p.x*6./(max(v,0.)+.12),3./(max(v,0.)+.07)));
vec3 W=mix(K*.14,S*.26,exp(-max(v,0.)*20.))*(.65+.7*q)+S*E*.1+S*exp(-z*z*9.)*.05*q;
c=mix(c,W,smoothstep(-e,e,v));
c+=(h(g)-.5)/170.;
#undef temporaleV
#undef temporaleH
"# },
Fx { id: "prato", name: "Prato al vento", over: false, cat: "Natura", src: r#"float e=1.2/R.y;vec2 s=vec2(.3,.12);float d=length(p-s);
c=mix(mix(C,A,.35)*.88,mix(B,A,.2)*.55,smoothstep(-.05,.5,p.y));
c+=C*(.35*exp(-d*3.5)+.45*smoothstep(.075,.065,d));
c=mix(c,mix(C,A,.4)*.9,smoothstep(.55,.85,n(vec2(p.x*1.2-T*.01,p.y*6.))*.65+n(vec2(p.x*3.,p.y*13.+4.))*.3)*.4);
float a=.0+.09*n(vec2(p.x*1.6,2.))+.02*n(vec2(p.x*9.,4.));c=mix(c,mix(A,B,.6)*.5+C*.12,smoothstep(e,-e,p.y-a));
for(int i=0;i<6;i++){float k=float(i),t=k/5.,S=62.*pow(.7,k),b=-.1-.078*k,H=.1+.054*k+.02*D*k;
b+=.011*sin(p.x*3.+k*3.)+.005*sin(p.x*7.+k)+.015;
float y=(p.y-b)/H;if(y>1.3)continue;float Y=max(y,0.);
float W=n(vec2(p.x*1.7-T*.42+k*.3,T*.07+k*.15)),Q=smoothstep(.3,.75,W);W+=-.25+.12*sin(T*1.1+p.x*6.+k);
float x=(p.x-W*Y*Y*H*.75*(.5+D))*S+k*13.7,I=floor(x);
vec3 lo=mix(mix(A,B,.6)*.36,B*.1+A*.03,t),hi=mix(mix(C,A,.45)*.8,mix(A,C,.25)*.6,t);
hi+=C*.35*exp(-abs(p.x-s.x)*2.6)*(1.-t*.55);hi*=.7+.6*Q;
c=mix(c,lo,smoothstep(.12,-.05,y));
for(int j=-1;j<2;j++){float q=I+float(j),r=h(vec2(q,k)),r1=fract(r*71.37);
float L=.55+.6*r,z=Y/L,X=q+.5+(r1-.5)*.9+(r1-.5)*1.1*z*z;
float w=.27*(1.-z*z);
float m=smoothstep(w+e*S,w-e*S,abs(x-X))*step(z,1.);
c=mix(c,mix(lo,hi,pow(z,1.4)*(.6+.5*r))*(1.+.25*sign(x-X)*z),m);}}
c*=.92;c+=(h(g)-.5)/170.;"# },
Fx { id: "riva", name: "Riva dall'alto", over: false, cat: "Natura", src: r#"float e=1.5/R.y;vec2 q=r2(-.38)*p;
float w=(n(vec2(q.y*2.2+3.,T*.03))-.5)*.3+(n(vec2(q.y*5.6,T*.05+4.))-.5)*.09,x=q.x-w;
float s=.2+.045*sin(T*.31),d=s-x;
vec3 N=mix(vec3(.85,.72,.55),mix(C,A,.3),.5)*.62;
N*=.84+.2*n(q*5.)+.16*n(q*vec2(60.,90.))+.08*sin(x*60.+n(q*4.)*9.)*smoothstep(.05,-.4,d);
c=mix(N,N*.5+A*.07,smoothstep(-.13,-.01,d));
vec2 z=q*7.5+vec2(T*.05,T*.02)+1.3*vec2(n(q*4.+T*.05),n(q*4.+7.-T*.04));
float a=n(z),b=n(z*1.25+5.-T*.06),g1=n(z*2.3+T*.05),g2=n(z*2.6+3.);
float j=pow(1.-abs(a-b),9.)*.65+pow(1.-abs(g1-g2),9.)*.5;
vec3 W=mix(mix(C,A,.55)*.72,A*.62,smoothstep(.0,.3,d));
W=mix(W,mix(B,A,.3)*.42,smoothstep(.2,.95,d+.25*(n(q*2.1+2.)-.5)));
W*=.85+.3*n(vec2(x*16.+T*.3,q.y*4.));W+=mix(C,A,.3)*j*.22*smoothstep(1.1,.1,d);
c=mix(c,W,smoothstep(-.005,.16,d)*.92+.08*step(0.,d));
c+=C*.12*smoothstep(.03,.0,abs(d+.004));
for(int i=0;i<4;i++){float k=float(i),t=fract(T*.045+k*.25),E=sin(t*3.1416);E*=E;
float I=floor(T*.045+k*.25)*3.1+k*7.;
float P=mix(-1.,s+.06,1.-(1.-t)*(1.-t)),y=P-(x+(n(vec2(q.y*3.1+I,t*1.5))-.5)*.16+(n(vec2(q.y*13.,I+T*.1))-.5)*.02);
float m=smoothstep(-e,.006,y),L=exp(-max(y,0.)*(22.-9.*D))*m;
c*=1.-.3*E*smoothstep(-.05,0.,y)*(1.-m);
c=mix(c,mix(C,vec3(1),.35)*.95,clamp(L*(.25+j*1.25)+m*exp(-max(y,0.)*7.)*j*j*.7+smoothstep(.014,.0,abs(y-.006))*.6,0.,1.)*E*.9);}
c*=.9;c+=(h(g)-.5)/170.;"# },
Fx { id: "ghiaccio", name: "Ghiaccio", over: false, cat: "Natura", src: r#"c=vec3(0);vec2 N=vec2(0);float E=0.;
for(int i=0;i<2;i++){float k=float(i),S=2.3+k*2.9;vec2 q=r2(.5+k)*p*S*vec2(1.,.72)+k*9.+vec2(T*.01,0);q+=.22*vec2(n(q*1.3),n(q*1.3+7.));
vec2 I=floor(q),F=q-I,M=vec2(0),W=vec2(0);float a=9.,b=9.;
for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){vec2 G=vec2(x,y),j=vec2(h(I+G+k),h(I+G+31.7));vec2 r=G+j*.9-F;float d=dot(r,r);if(d<a){b=a;a=d;M=I+G;W=r;}else if(d<b)b=d;}
float L=sqrt(b)-sqrt(a);vec2 m=vec2(h(M+2.3),h(M+8.1))-.5;
float V=smoothstep(.0,.035+3.*S/R.y*.5,L);N+=V*m*(1.-k*.45)+V*W*.22;
E+=smoothstep(.05,.0,L)*(.55-.2*k)+.2*smoothstep(.22,.0,L);}
vec2 q=p+N*.42;float v=f(q*1.5+T*.03);
vec2 l=vec2(sin(T*.11)*.7,.25+.2*cos(T*.09));
float s=dot(normalize(vec3(N*1.7,1.)),normalize(vec3(l-p,.8)));
c=mix(B*.2,mix(A,C,.25)*.8,smoothstep(.2,.75,v));
c=mix(c,mix(C,vec3(1),.3)*.9,pow(max(s,0.),14.)*(.35+D*.65));
c+=C*E*(.1+.35*exp(-length(p-l)*1.8));
c+=A*.25*pow(1.-max(s,0.),2.);
c*=.8-.28*dot(p,p);c+=(h(g)-.5)/170.;"# },
Fx { id: "magma", name: "Magma", over: false, cat: "Natura", src: r#"vec3 F=A*(.6+.5*A),G=mix(C,A,.1);
float y=.56-p.y,z=.75/(y+.22);
vec2 q=vec2(p.x*z*1.7,z*2.6+T*.02);vec2 w=q+.55*vec2(n(q*1.7),n(q*1.7+5.))+.14*vec2(n(q*6.),n(q*6.+8.));
vec2 I=floor(w),L=w-I,M=vec2(0);float a=9.,b=9.;
for(int j=-1;j<2;j++)for(int i=-1;i<2;i++){vec2 H=vec2(i,j),r=H+.5+.42*sin(6.28*vec2(h(I+H),h(I+H+17.3))+T*.05)-L;float d=dot(r,r);if(d<a){b=a;a=d;M=I+H;}else if(d<b)b=d;}
float E=sqrt(b)-sqrt(a),r=h(M+3.1),t=.05+.07*n(q*.8+T*.04)*(.4+D);
float j=f(q*4.5),J=f(q*4.5+vec2(.0,.18));
vec3 K=mix(B*.07,B*.3+A*.05,clamp((j-J)*3.2+.35,0.,1.))*(.6+.6*r);
float p1=.75+.25*sin(T*.6+r*6.+q.x);
c=K+F*.55*exp(-max(E-t,0.)*9.)*p1;
float m=smoothstep(t+.03,t-.03,E);
float v=f(q*2.2+vec2(T*.03,-T*.12));
c=mix(c,mix(F*.85,G,smoothstep(.3,.72,v)*smoothstep(.0,.9,1.-E/(t+.01)))*(.7+.45*v),m);
float k=smoothstep(.4,.02,y);
c=mix(c,mix(F*.5,B*.22,smoothstep(.3,.6,p.y)),k*k*.9);
c+=F*.3*smoothstep(.35,.8,f(vec2(p.x*2.+T*.03,p.y*3.-T*.09)))*smoothstep(.5,.0,y+.05);
c=1.-exp(-c*1.3);c+=(h(g)-.5)/170.;"# },
Fx { id: "stellata", name: "Notte stellata", over: false, cat: "Natura", src: r#"float e=1.5/R.y;vec3 K=mix(vec3(.02,.03,.08),B,.5);
vec2 q=r2(.3*sin(T*.006))*(p-vec2(-.25,-.35)),w=r2(-.95)*(q-vec2(.16,.35));
c=mix(mix(A,C,.2)*.42,K*.28,smoothstep(-.45,.25,p.y));
float a=f(w*vec2(2.2,3.)+3.),b=f(w*vec2(3.2,5.)+a*1.4+9.),B1=exp(-w.y*w.y*(13.+16.*a)),z=exp(-w.y*w.y*(60.+70.*a));
float k=smoothstep(.42,.7,b)*z;
c+=(mix(A,B,.35)*.55*a+mix(C,A,.25)*.85*pow(b,1.4)*z)*B1*(.6+D*.75);
c*=1.-.6*k;
float s=star(q,58.,.22)*.55+star(q+7.,95.,.16+.3*D)*.6*(.35+B1)+star(q+3.,30.,.07)*1.1+star(q+1.7,140.,.5)*B1*.5;
c+=mix(C,vec3(1),.5)*s*(1.-.6*k)*smoothstep(-.4,-.1,p.y);
float y=-.36+.07*n(vec2(p.x*2.3,3.));c=mix(c,B*.1+A*.05,smoothstep(e,-e,p.y-y-.006*n(vec2(p.x*70.,1.))));
for(int i=0;i<3;i++){float j=float(i),S=15.-j*4.6,x=p.x*S+j*4.3,I=floor(x),r=h(I+j*9.);
float H=(.1+.16*r+.09*j)*(.3+1.1*smoothstep(.15,.95,abs(p.x+.1-.1*j))),G=-.44-.03*j,t=(p.y-G)/H;
float l=abs(x-I-.5+(r-.5)*.25),W=fract(-t*(7.+3.*r)+r),d=.4*pow(max(1.-t,0.),.8)*(.5+.5*W)+.018;
d-=.05*n(vec2(x*9.,t*40.));
float m=smoothstep(d+e*S,d-e*S,l)*step(t,1.);m=max(m,smoothstep(e,-e,p.y-G-.02));
c=mix(c,mix(B*.09+A*.03,vec3(.004,.005,.01),j*.5),m);}
c+=(h(g)-.5)/170.;"# },
Fx { id: "saturno", name: "Pianeta e anelli", over: false, cat: "Spazio", src: r#"float e=1.5/R.y;vec2 s=vec2(.15,.0);vec2 q=r2(-.38)*(p-s);float r=length(q),P=.235;
vec3 K=mix(B,A,.15);
float a=f(p*1.6+vec2(T*.006,3.)),b=f(p*2.6+a*1.5+8.);
c=K*.1+K*.42*a*a+A*.35*pow(b,3.)*(1.-u.x*.5);
c+=mix(C,vec3(1),.4)*(star(p+T*.0006,64.,.2)*.6+star(p+3.,110.,.25)*.45+star(p+9.,28.,.07));
vec3 L=normalize(vec3(-.75,.42,.5));
vec2 w=vec2(q.x,q.y/.27);float d=length(w),x=d/P;
float t=n(vec2(d*55.,1.))*.5+n(vec2(d*150.,4.))*.3+n(vec2(d*330.,7.))*.2;
float m=smoothstep(1.28,1.34,x)*smoothstep(2.42,2.36,x);
m*=.3+.9*smoothstep(.2,.75,t);m*=1.-.88*smoothstep(1.94,1.965,x)*smoothstep(2.06,2.035,x);m*=mix(.45,1.,smoothstep(1.45,1.6,x));
vec2 z=r2(T*.05)*(w/max(d,.01));m*=.86+.28*n(z*3.+d*20.);
vec3 G=mix(mix(C,A,.25),mix(A,B,.45),smoothstep(1.4,2.5,x)+.3*t-.15)*(.72+.35*q.x/-.5*.5);
float H=dot(w,normalize(vec2(.75,.6))),V=abs(dot(w,normalize(vec2(-.6,.75))));
G*=1.-.9*smoothstep(P*1.04,P*.9,V)*step(0.,H);
m*=.5+.5*D;
c=mix(c,G,m*.92);
if(r<P+.13){float y=sqrt(max(P*P-r*r,0.))/P;vec3 N=vec3(q/P,y);
float l=dot(N,L),B1=N.y*.96-.27*y;
float v=n(vec2(B1*9.,2.))*.6+n(vec2(B1*23.,5.))*.3+.14*f(vec2(atan(N.x,y+.2)*3.+T*.03,B1*16.));
vec3 W=mix(mix(A,B,.3)*.9,mix(C,A,.2),smoothstep(.25,.75,v));
W*=.03+1.05*smoothstep(-.12,.95,l);
float Y=(N.y+.42*y)*3.6;W*=1.-.55*smoothstep(.25,.0,abs(Y-1.15))*step(0.,l);
W+=mix(A,C,.4)*pow(1.-y,3.)*.55*smoothstep(-.1,.6,l);
c=mix(c,W,smoothstep(P+e*.5,P-e*.5,r));
c+=mix(A,C,.3)*.35*exp(-max(r-P,0.)*60.)*step(P,r)*smoothstep(-.2,.9,dot(q/r,L.xy))*(1.-m);
if(q.y<0.)c=mix(c,G,m*.94*smoothstep(0.,-.004,q.y));}
c+=(h(g)-.5)/170.;"# },
Fx { id: "buconero", name: "Buco nero", over: false, cat: "Spazio", src: r#"vec2 q=r2(.22)*(p-vec2(0,.01));
float s=.17+.03*sin(T*.05);
vec3 P=vec3(0,14.*s,-14.),V=normalize(vec3(q*1.02,1.));
V.yz=vec2(V.y-s*V.z,V.z+s*V.y)/sqrt(1.+s*s);
P+=V*5.2;vec3 M=cross(P,V);float h2=dot(M,M),k=0.,X=0.;vec3 a=vec3(0),b=vec3(0);
for(int i=0;i<25;i++){float s2=dot(P,P),r=sqrt(s2);if(r<1.||r>10.5)break;float t=.03+.172*r;
V-=P*(1.5*h2/(s2*s2*r))*t;vec3 N=P+V*t;
if(N.y*P.y<0.){vec3 H=mix(P,N,P.y/(P.y-N.y));float l=length(H);if(l>2.3&&l<8.6){if(k<.5)a=vec3(H.xz,1.);else if(k<1.5)b=vec3(H.xz,1.);k+=1.;}}
P=N;if(dot(P,P)<1.05)X=1.;}
V=normalize(V);vec2 w=V.xy/(abs(V.z)+.5);
float z=n(q*2.+4.+T*.006)*.6+n(q*4.6+1.)*.35;
c=(star(w,46.,.22)*.8+star(w+4.,80.,.3)*.5)*mix(C,vec3(1),.4)+B*.3*z*z+A*.16*pow(n(q*3.4+z*3.+9.),2.5);
c*=1.-X;
for(int i=0;i<2;i++){vec3 H=i==0?b:a;float l=length(H.xy);vec2 y=r2(-T*.16)*H.xy,Y=r2(-T*.16+l*.9)*H.xy;
float v=n(vec2(l*4.2,2.))*.34+n(Y*1.15)*.32+n(Y*2.8+vec2(l*3.,0))*.32;
float E=smoothstep(2.3,3.,l)*smoothstep(8.6,4.2,l)*H.z,t=pow(2.9/max(l,2.3),1.35);
float dp=1.-.55*H.x/max(l,1.);dp*=dp;
vec3 W=mix(mix(B,A,smoothstep(.15,.45,t)),mix(C,vec3(1),.3),smoothstep(.45,1.05,t));
float m=E*smoothstep(.12,.7,v);
c=mix(c,W*(.25+1.5*v)*t*dp*(.7+D*.8)*1.5,clamp(m*1.05,0.,.97));}
c+=A*.1*exp(-abs(length(q)-.2)*7.);
c=1.-exp(-c*1.5);c+=(h(g)-.5)/170.;"# },
Fx { id: "eclissi", name: "Eclissi", over: false, cat: "Spazio", src: r#"float e=1.5/R.y,P=.17;vec2 q=p-vec2(0,.02);float r=length(q);vec2 d=q/max(r,.001);
float x=max(r-P,0.);vec2 w=r2(T*.006)*d;
float a=f(w*1.7+vec2(4.,T*.02)),b=f(w*5.+x*1.2+vec2(9.,-T*.03)),j=n(w*17.+vec2(x*3.,T*.04)),J=n(w*34.+x*4.);
float S=pow(a*1.7,2.7);
c=B*.09+mix(B,A,.3)*.22*exp(-r*1.8);
c+=mix(C,vec3(1),.4)*(star(p,60.,.2)*.5+star(p+5.,105.,.25)*.4)*smoothstep(.25,.6,r);
float k=exp(-x*(19.-9.*min(S,1.1)*(.5+D)))*(.55+.9*b*b+.3*j*J*2.);
float K=exp(-x*(9.-5.2*min(S,.85)))*(.1+1.3*b*b*(.55+.9*j))*min(.3+S,1.)*(.35+D*.7);
c+=mix(C,vec3(1),.25)*k*.72+mix(A,C,.35)*K*.75+A*.2*exp(-x*5.);
c+=mix(C,vec3(1),.6)*exp(-x*120.)*.55;
float y=smoothstep(.52,.86,n(w*6.+3.))*exp(-x*(70.-20.*n(w*23.)))*.9;c+=mix(A,vec3(1.,.35,.4),.35)*y*1.1;
vec3 M=B*.035+mix(A,C,.3)*.05*pow(r/P,5.)+B*.035*f(q*14.);
c=mix(c,M,smoothstep(P+e*.6,P-e*.6,r));
vec2 z=q-P*1.0*vec2(cos(.75+.1*sin(T*.05)),sin(.75+.1*sin(T*.05)));float l=length(z);
c+=mix(C,vec3(1),.6)*(.0009/(l*l+.0006)+.0026/(l+.012)*exp(-l*5.))*(.72+.15*sin(T*.4));
c=1.-exp(-c*1.35);c+=(h(g)-.5)/170.;"# },
Fx { id: "orbite", name: "Orbite", over: false, cat: "Spazio", src: r#"float e=1.3/R.y;vec2 q=r2(.16)*(p-vec2(-.04,.0));float s=.36+.04*sin(T*.04);
float a=f(p*1.4+T*.008),z=n(p*3.+a*3.+5.);
c=mix(B*.1,mix(B,A,.3)*.5,a*a*1.3)+A*.22*pow(z,3.);
c+=mix(C,vec3(1),.4)*(star(p,66.,.18)*.5+star(p+5.,115.,.25)*.4);
vec2 w=vec2(q.x,q.y/s);float r=length(w),t=atan(w.y,w.x),G=length(vec2(w.x,w.y/s))/max(r,.001);
vec3 Z=mix(C,vec3(1),.35);
c+=mix(A,C,.4)*.3*exp(-r*3.4);
float l=length(q);
vec3 Y=mix(mix(A,C,.55),Z,smoothstep(.052,.02,l))*smoothstep(.052+e,.052-e*2.,l);
c+=mix(C,A,.3)*(.0042/(l*l+.005))+Y;
for(int i=0;i<7;i++){float k=float(i),O1=.13+.095*k+.011*k*k,v=.34/(1.+k+.12*k*k),y=k*2.4+T*v;
vec2 H=vec2(cos(y),sin(y));float dz=mod(y-t,6.28318)/6.28318;
float m=smoothstep(e*1.5,0.,abs(r-O1)/G);
vec3 K=mix(mix(A,C,fract(k*.38+.2)),mix(A,B,.6),fract(k*.62)*.7);
c+=K*m*(.1+.85*(1.-dz)*(1.-dz)*(1.-dz)*(1.-dz)*(.4+D));
float W=(.009+.016*fract(k*.618+.3))*(1.-.18*H.y)*(.7+.5*D);if(i==4)W*=1.5;
vec2 x=q-O1*H*vec2(1.,s);float j=length(x);
if(j<W*2.4){vec3 N=vec3(x/W,sqrt(max(1.-j*j/(W*W),0.)));float L=dot(N,normalize(vec3(-H.x,-H.y*s,.35)));
vec3 X=mix(K*.9,mix(A,B,.5),.45*n(vec2(x.y/W*3.+k,k)))*(.05+1.1*smoothstep(-.15,.9,L));
if(i==4){vec2 U=r2(.5)*x;U.y/=.3;float g1=length(U)/W;m=smoothstep(1.35,1.45,g1)*smoothstep(2.1,1.95,g1)*.75;c=mix(c,K*.75,m*(U.y<0.?1.:smoothstep(W-e,W+e,j)));
c=mix(c,X,smoothstep(W+e*.6,W-e*.6,j)*(U.y<0.?1.-m:1.));}
else c=mix(c,X,smoothstep(W+e*.6,W-e*.6,j)*(l<.052&&H.y>0.?0.:1.));
}c+=K*.1*exp(-max(j-W,0.)*70.)*step(W,j);}
c+=(h(g)-.5)/170.;"# },
Fx { id: "pulsar", name: "Pulsar", over: false, cat: "Spazio", src: r#"float e=1.5/R.y,t=T*.16;vec2 q=p;float r=length(q)+.0001;
vec3 X=normalize(vec3(sin(t)*.72,.78+.1*sin(t*.7),cos(t)*.72));
vec2 d=normalize(X.xy);float L=length(X.xy);
float a=f(q*1.7+T*.01+2.),b=f(r2(T*.008)*q*3.+a*1.8+6.);
c=B*.07+mix(B,A,.35)*.75*pow(b,2.2)*exp(-r*1.3)+A*.25*pow(a,3.);
c+=mix(C,vec3(1),.4)*(star(p,62.,.2)*.6+star(p+5.,108.,.25)*.4);
float x=dot(q,d),y=dot(q,vec2(-d.y,d.x));
for(int i=0;i<2;i++){float s=i==0?1.:-1.,l=x*s,Z=X.z*-s;
float w=.006+.13*max(l,0.)*(1.+.25*Z)/max(L,.35),E=exp(-y*y/(w*w))*smoothstep(-.004,.05,l);
float v=.55+.9*n(vec2(l*5.-T*.45,y/w*1.1+s*4.))*n(vec2(l*12.-T*.9,y/w*2.3+9.))*1.6;
c+=(mix(A,C,.3)*E*v*.75+mix(C,vec3(1),.5)*exp(-y*y/(w*w*.05))*smoothstep(0.,.03,l)*.6)*exp(-max(l,0.)*(2.6-1.3*D))*(1.+.45*Z);}
for(int i=0;i<4;i++){float k=float(i),Q=(.13+.1*k+.02*k*k)*(1.+.03*sin(T*.3+k));
for(int j=0;j<2;j++){float s=j==0?1.:-1.,F=.95-.3*(j==0?X.z:-X.z)*.4;
vec2 w=vec2(x/max(L,.5),y/F);float R1=length(w)+.0001,S=w.y/R1,z=R1-Q*S*S;
float m=smoothstep(.0035+e,.0,abs(z)*(.55+.45*abs(S)))*step(0.,w.y*s);
c+=mix(A,C,.45)*m*(.34-.055*k)*(.45+D*.7)*(.55+.45*sin(atan(w.x,w.y*s)*3.-T*.7+k*1.5))*smoothstep(.02,.07,R1);}}
c+=mix(C,vec3(1),.5)*(.0011/(r*r+.0009))+mix(A,C,.4)*(.016/(r+.05))*.9;
c+=mix(C,vec3(1),.7)*smoothstep(.026+e,.026-e,r);
c=1.-exp(-c*1.3);c+=(h(g)-.5)/170.;"# },
Fx { id: "ammasso", name: "Ammasso stellare", over: false, cat: "Spazio", src: r#"vec2 q=p-vec2(.06*sin(T*.03),.04*cos(T*.023));float r=length(q);
float a=f(q*1.5+vec2(T*.008,2.)),b=f(q*2.5+a*1.7+vec2(7.,-T*.01)),H=n(q*3.1+b*1.4+15.)*.65+n(q*7.+b*2.)*.35;
c=B*.1+mix(B,A,.25)*1.1*pow(a,2.)*exp(-r*1.1)+A*1.15*pow(b,3.)*exp(-r*.9)+mix(C,A,.3)*.3*exp(-r*r*9.)*(.4+b);
c*=1.-.65*smoothstep(.45,.72,H)*smoothstep(0.,.25,r);
for(int i=0;i<5;i++){float k=float(i),t=fract(k/5.+T*.008),I=floor(k/5.+T*.008);
float S=mix(18.,2.4,t*(1.4-.4*t)),E=smoothstep(0.,.25,t)*smoothstep(1.,.75,t);
vec2 w=q*mat2(.8,.6,-.6,.8)*S+k*13.7+I*3.3,j=floor(w),l=fract(w)-.5;float s=h(j+k),v=fract(s*57.31);
l+=(vec2(h(j+5.1),fract(s*331.9))-.5)*.5;float d=length(l);
float U=fract(s*913.7),z=(U*=U,U*=U,.0007+.007*U*(.4+t));
float m=z/(d*d+.0006+.3*z)*smoothstep(.25,.02,d);
float V=length(j+.5-k*13.7-I*3.3)/S,G=smoothstep(0.,.12,.34+.5/(1.+V*V*14.)+.06+D*.14-s);
c+=mix(mix(C,vec3(1),.5),v<.33?A:v<.66?C:mix(B,A,.4)*1.3,.6)*min(m,2.4)*G*E*(.45+.8*U+.25*t);}
c+=mix(C,vec3(1),.5)*(star(q,105.,.5*exp(-r*2.5)+.12)*.55);
c=1.-exp(-c*1.3);c+=(h(g)-.5)/170.;"# },
Fx { id: "gassoso", name: "Gigante gassoso", over: false, cat: "Spazio", src: r#"float e=1.5/R.y;vec2 s=vec2(.3,-.28);float P=.78;vec2 q=r2(-.2)*(p-s);float r=length(q);
vec3 L=normalize(vec3(-.62,.5,.6));
c=B*.08+mix(B,A,.3)*.35*pow(f(p*2.+4.),2.);
c+=mix(C,vec3(1),.4)*(star(p,62.,.2)*.6+star(p+5.,110.,.25)*.4);
float k=max(r-P,0.),G=smoothstep(-.25,.9,dot(normalize(q),normalize(L.xy)));
c+=mix(A,C,.35)*(.42*exp(-k*42.)+.16*exp(-k*9.))*G;
if(r<P+e){float z=sqrt(max(P*P-r*r,0.))/P;vec3 N=vec3(q/P,z);
vec2 w=vec2(atan(N.x,z+.02)*1.25+T*.008,N.y*1.35);
vec2 O1=vec2(-.28+.0*T,.2),x=vec2(atan(N.x,z+.02)*1.25,N.y*1.35)-O1;x.y*=1.75;float j=length(x),V=exp(-j*j*26.);
vec2 X=r2(V*3.2-T*.06)*x;
float a=f(vec2(w.x*3.2,w.y*7.)+vec2(0,T*.015)),b=f(vec2(w.x*5.+a*1.5-T*.012,w.y*15.+a*2.6));
float y=w.y+(a-.5)*.13*(.1+D)+(b-.5)*.04+.055*V*sign(x.y)*(1.-V);
float v=n(vec2(y*7.5,3.))*.55+n(vec2(y*19.,8.))*.3+.22*b;
vec3 W=mix(mix(B,A,.25)*.62,mix(A,C,.2)*.95,smoothstep(.25,.58,v));W=mix(W,mix(C,A,.08),smoothstep(.55,.8,v)*.85);
W*=.86+.28*b;
float U=f(X*9.+4.)*.6+.4*n(vec2(j*26.-X.x*3.,2.));
vec3 Z=mix(mix(A,B,.35)*.75,mix(C,A,.35),smoothstep(.3,.7,U));
W=mix(W,Z,smoothstep(.27,.15,j+(b-.5)*.07));W+=C*.16*smoothstep(.05,.0,abs(j-.25+(b-.5)*.06));
float l=dot(N,L);W*=.02+1.02*smoothstep(-.18,1.,l);
W=mix(W,mix(A,C,.35)*.9*smoothstep(-.2,.7,l),pow(1.-z,3.5)*.75);
c=mix(c,W,smoothstep(P+e*.5,P-e*.5,r));}
c*=.92;c+=(h(g)-.5)/170.;"# },
Fx { id: "curvatura", name: "Curvatura", over: false, cat: "Spazio", src: r#"vec2 m=vec2(.16*sin(T*.07),.09*cos(T*.053));vec2 q=p-m;q+=m*1.6*dot(q,q);
float r=length(q)+.0005,a=atan(q.y,q.x)+.35*r*sin(T*.04);vec2 d=q/r;
float L=log(r);
float w=f(d*1.5+vec2(L*1.1-T*.09,L*.5)),W=f(d*2.8+vec2(4.,-L*1.6+T*.13));
c=mix(B*.1,mix(A,B,.45)*.55,smoothstep(.25,.8,w)*smoothstep(0.,.5,r));
c+=mix(A,C,.25)*.6*pow(W,3.)*smoothstep(.02,.45,r);
for(int i=0;i<5;i++){float k=float(i),S=14.+k*11.,x=a/6.28318*S+k*.37,I=mod(floor(x),S);
float v=h(vec2(I,k+2.)),y=(fract(x)-.5+(h(vec2(k,I))-.5)*.4);
float t=fract(v*7.3+T*(.03+.035*v)+k*.21),H=exp(mix(-3.6,.35,t)),Z=(.22+.4*v)*(.6+.8*D);
float l=(L-log(H))/Z,E=exp(-l*l*(l>0.?9.:1.6))*smoothstep(0.,.2,t)*smoothstep(1.,.7,t);
float s=.07+.09*v,b=exp(-y*y/(s*s))*smoothstep(.5,.3,abs(y));
c+=mix(pal(v*3.+k*.3),C,.45)*E*b*step(v,.5+.35*D)*(.35+1.1*smoothstep(0.,.5,r));}
c+=mix(C,A,.35)*(.55*exp(-r*r*240.)+.3*exp(-r*9.));
c=1.-exp(-c*1.25);c+=(h(g)-.5)/170.;"# },
Fx { id: "cometa", name: "Cometa", over: false, cat: "Spazio", src: r#"vec2 s=vec2(-.34+.03*sin(T*.05),-.13+.02*cos(T*.041)),q=p-s,d=normalize(vec2(.86,.42));
float x=dot(q,d),y=dot(q,vec2(-d.y,d.x)),r=length(q),X=max(x,0.);
float a=f(p*1.5+vec2(T*.01,4.)),b=f(p*2.7+a*1.6+vec2(T*.014,0));
c=B*.1+mix(B,A,.2)*.55*a*a+A*.2*pow(b,3.);
vec2 z=p+vec2(T*.004,T*.002);
c+=mix(C,vec3(1),.4)*(star(z,58.,.2)*.7+star(z+5.,105.,.25)*.45+star(z+9.,24.,.06));
float k=smoothstep(-.02,.03,x);
float w=.012+.075*X,t=y/w,v=n(vec2(t*3.2+4.,x*2.2-T*.35))*.5+n(vec2(t*7.5,x*4.-T*.6))*.3+n(vec2(t*17.,x*6.-T*.9))*.2;
c+=mix(A,C,.45)*exp(-t*t*1.1)*k*exp(-X*(1.9-D*.9))*(.25+1.5*v*v)*1.05;
c+=mix(C,vec3(1),.3)*exp(-t*t*14.)*k*exp(-X*3.2)*.6;
float Y=y+.34*X*X+.03*X,W=.018+.2*X;t=Y/W;
v=f(vec2(t*2.4+x*1.2,x*2.4-T*.16)+a);
float E=exp(-t*t*(t>0.?3.2:1.))*k*exp(-X*1.7);
c+=mix(mix(C,A,.45),mix(A,B,.3),smoothstep(0.,.9,X))*E*(.35+.95*v)*(.55+.6*D);
float R1=length(vec2(x*(x<0.?1.5:.75),y));
c+=mix(C,A,.25)*(.55*exp(-R1*17.)+.3*exp(-R1*6.))+mix(C,vec3(1),.6)*(.00042/(r*r+.00028));
c=1.-exp(-c*1.3);c+=(h(g)-.5)/170.;"# },
Fx { id: "albaspazio", name: "Alba orbitale", over: false, cat: "Spazio", src: r#"float e=1.5/R.y,P=1.5;vec2 s=vec2(-.12,-1.62),q=p-s;float r=length(q),k=r-P;
float a=.3+.03*sin(T*.03),H=.006+.014*sin(T*.045);vec2 S=s+(P+H)*vec2(sin(a),cos(a));
float l=length(p-S),G=exp(-l*l*3.2),g1=exp(-l*1.5);
vec3 K=mix(B,A,.25);
c=K*.06+mix(C,vec3(1),.4)*(star(p+T*.0008,60.,.2)*.6+star(p+5.,108.,.25)*.4)*(1.-G)*smoothstep(.0,.12,k);
c+=mix(B,A,.3)*.25*pow(f(p*2.+3.),2.5)*smoothstep(0.,.3,k);
float x=max(k,0.);
c+=(mix(C,vec3(1),.3)*exp(-x*95.)*1.1+mix(A,C,.35)*exp(-x*34.)*.8+mix(A,B,.35)*exp(-x*11.)*.5)*(.1+1.1*g1);
c+=mix(C,vec3(1),.55)*(.0022/(l*l+.0016)*smoothstep(-.02,.02,k+.008))+mix(C,A,.4)*.5*exp(-l*5.)*(.4+D*.7);
c+=mix(C,A,.3)*.3*exp(-abs(p.y-S.y+.12*(p.x-S.x))*70.)*exp(-abs(p.x-S.x)*3.);
if(k<e){float z=sqrt(max(P*P-r*r,0.))/P;vec3 N=vec3(q/P,z);N.yz=r2(-1.05)*N.yz;
vec2 w=vec2(atan(N.x,N.z)+T*.006,N.y);
float v=f(w*vec2(5.,7.)+1.4*f(w*9.+2.)),V=f(w*vec2(5.,7.)+vec2(-.12,-.1)+1.4*f(w*9.+2.)),m=smoothstep(.45,.75,v);
float E=exp(k*15.)*(.15+1.2*g1),F=exp(k*4.2)*G;
vec3 W=K*.07+mix(K*.2,mix(C,A,.35),m*clamp((v-V)*3.+.6,0.,1.))*(E*.75+F*.5+.05);
float j=smoothstep(.5,.72,n(w*7.+4.))*(1.-m)*smoothstep(-.03,-.22,k)*(1.-.8*F);
W+=mix(C,A,.3)*j*(star(w,58.,.5)*.8+star(w+3.,100.,.7)*.55+.08*n(w*30.));
W+=mix(A,C,.3)*(exp(k*26.)*.75+exp(k*90.)*.5)*(.1+1.1*g1);
c=mix(c,W,smoothstep(e*.5,-e*.5,k));}
c=1.-exp(-c*1.3);c+=(h(g)-.5)/170.;"# },
Fx { id: "meshgrad", name: "Gradiente mesh", over: false, cat: "Astratto", src: r#"vec2 q=p+(.08+.14*D)*vec2(sin(p.y*3.1+T*.17),cos(p.x*2.7-T*.13));q+=.06*sin(q.yx*5.+T*vec2(.11,-.14));
float W=0.;
for(int i=0;i<7;i++){float k=float(i);vec2 m=vec2(sin(T*(.05+.009*k)+k*2.4)*.9,cos(T*(.06+.008*k)+k*1.9)*.52);vec2 e=q-m;e=r2(k*.9)*e;e.x*=.62;float w=1./(dot(e,e)+.018);w*=w;
vec3 a=k<1.?A:k<2.?B*.55:k<3.?mix(A,C,.72)*.95:k<4.?B:k<5.?mix(A,B,.45)*.5:k<6.?A*.8:B*.3;c+=a*w;W+=w;}
c/=W;float l=dot(c,vec3(.33));c=mix(vec3(l),c,1.18)*(.82+.22*u.y);c+=(h(p*37.)-.5)*.018;"# },
Fx { id: "nastri", name: "Nastri di seta", over: false, cat: "Astratto", src: r#"float e=1.5/R.y;vec3 bg=mix(B*.28,A*.1,smoothstep(-.6,.6,p.y+p.x*.3))+A*.12*exp(-dot(p-vec2(.4,.2),p-vec2(.4,.2))*3.);
vec2 q=r2(-.32)*p;float Z=1.;
for(int i=0;i<5;i++){float k=4.-float(i),x=q.x+k*.37;
float y=.34-.16*k+.11*sin(x*1.7+T*.13+k*1.7)+.05*sin(x*3.1-T*.1+k*2.6);
float t=x*(1.25+.16*k)+T*.14+k*2.1+.7*sin(x*1.3-T*.08+k);
float s=sin(t),w=(.1+.1*D)*(.06+.94*abs(s))+.002,v=(q.y-y)/w,d=abs(q.y-y)-w,sh=1.-.55*smoothstep(.1,-.02,abs(q.y-y+.035)-w);if(d>e){Z*=sh;continue;}
float a=t+v*.95*(s>0.?1.:-1.),l=.5+.5*cos(a-.7);
vec3 m=mix(mix(B*.25,A,smoothstep(.05,.8,l)),mix(B*.18,mix(B,A,.3),smoothstep(.1,.95,l)),smoothstep(.05,-.05,s));
m+=C*.55*pow(max(0.,cos(a-1.15)),14.)+mix(A,B,.45)*.3*pow(max(0.,cos(a+1.9)),6.);
m*=.965+.035*sin(v*17.+sin(x*3.)*2.);m+=C*.16*smoothstep(-.008,-.001,d);m*=.55+.11*k;
float z=smoothstep(e,-e,d);c+=m*z*Z;Z*=sh*(1.-z);if(Z<.004)break;}c+=bg*Z;c+=(h(p*37.)-.5)*.014;"# },
Fx { id: "vetro", name: "Vetro liquido", over: false, cat: "Astratto", src: r#"
#define vetroB(q) (.5+.5*sin((q).x*8.+(q).y*5.+1.4*sin((q).y*3.1+T*.13)+.8*sin((q).x*2.7-T*.1)))
float s=0.;vec2 G=vec2(0);
for(int i=0;i<7;i++){float k=float(i);vec2 m=vec2(sin(T*(.07+.012*k)+k*2.1)*.72,sin(T*(.09+.01*k)+k*1.3+1.)*.36),q=p-m;float r=.07+.07*h(k+2.)+.035*D,z=dot(q,q)+.001;s+=r*r/z;G-=2.*r*r*q/(z*z);}
float e=(s-1.)/(length(G)+.001);float m=smoothstep(-1.5/R.y,1.5/R.y,e),z=clamp(1.-1./max(s,1.),0.,1.);
vec2 N=-G/(length(G)+2.5);float b=pow(1.-z,2.2);vec2 o1=N*b*.3*m-p*.0;
vec3 v=vec3(vetroB(p-o1*.88),vetroB(p-o1),vetroB(p-o1*1.13));vec3 w=smoothstep(.0,1.,v);
c=mix(B*.3,A*.85,w)+C*.35*pow(w,vec3(7.));c*=.5+.35*u.y;
float S=0.;c*=1.-.45*(1.-m)*smoothstep(.07,0.,-e+.02*N.y);
float L=dot(N,normalize(vec2(-.5,.85)));c=mix(c,c*1.25+A*.05,m);
c+=m*C*(.75*pow(max(L,0.),3.)*smoothstep(.55,.95,b)+.35*pow(max(-L,0.),4.)*smoothstep(.6,1.,b)+.07*b);
c+=m*C*.3*smoothstep(.5,.9,L)*smoothstep(.3,.42,b)*smoothstep(.62,.45,b);c+=(h(p*37.)-.5)*.014;
#undef vetroB
"# },
Fx { id: "sfere", name: "Sfere fuse", over: false, cat: "Astratto", src: r#"
#define sfereU(q,a) x=length((q)-a.xyz)-a.w;e=max(K-abs(d-x),0.)/K;d=min(d,x)-e*e*K*.25;
#define sfereM(q) d=length((q)-s0.xyz)-s0.w;sfereU(q,s1)sfereU(q,s2)sfereU(q,s3)sfereU(q,s4)
float d,x,e,K=.42,t=T*.16;
vec4 s0=vec4(sin(t)*.35,cos(t*1.3)*.2,0,.5+.1*D),s1=vec4(.95+.25*sin(t*1.1+1.),.3*sin(t*.9),.1,.38),s2=vec4(-.95+.25*cos(t*.8),.25*cos(t*1.2+2.),-.1,.42),s3=vec4(.5*sin(t*.7+3.),.68+.12*sin(t),-.25,.26),s4=vec4(.6*cos(t*.9+4.),-.62+.1*cos(t*1.4),.2,.3);
c=mix(B*.2,mix(A,B,.5)*.55,smoothstep(.95,0.,length(p-vec2(0,-.05))));
vec3 r=normalize(vec3(p,-1.5)),P=vec3(0,0,3.2);float a=1.9,near=9.,na=3.2;
for(int i=0;i<22;i++){sfereM(P+r*a)if(d<near){near=d;na=a;}a+=d;if(d<.002||a>4.6||d>near+.06)break;}
c+=A*.2*exp(-max(near,0.)*6.);float px=3.2/(1.5*R.y),m0=smoothstep(px*1.6+.0021,.0021,near);
if(m0>0.){P+=r*na;vec2 E=vec2(.006,0);float dd;sfereM(P)dd=d;vec3 N;sfereM(P+E.xyy)N.x=d-dd;sfereM(P+E.yxy)N.y=d-dd;sfereM(P+E.yyx)N.z=d-dd;N=normalize(N);
vec3 v=reflect(r,N);float F=1.-max(dot(N,-r),0.),l=max(dot(N,normalize(vec3(-.5,.8,.5))),0.);F*=F*F;
vec3 m=mix(B*.22,A,smoothstep(0.,1.,l*.75+.25*(.5+.5*N.y)+.12))*(.55+.4*l);
m+=mix(A,B,.5+.5*v.x)*F*.55+mix(B,C,.35)*.3*smoothstep(-.1,-.9,N.y);
m+=C*.7*smoothstep(.55,.75,v.y)*smoothstep(.75,.5,abs(v.x+.25))*smoothstep(-.1,.3,v.z);m+=C*.2*smoothstep(.12,.0,abs(v.x-.72))*smoothstep(.6,.1,abs(v.y));
c=mix(c,m,m0);}c+=(h(p*37.)-.5)*.012;
#undef sfereM
#undef sfereU
"# },
Fx { id: "raso", name: "Raso", over: false, cat: "Astratto", src: r#"
#define rasoH(q) (sin((q).x*4.2+1.7*sin((q).y*1.5+T*.11)+1.1*sin((q).x*1.7-(q).y*1.3+T*.08))+.42*sin((q).x*9.5+(q).y*2.4+2.1*sin((q).y*2.3-T*.09))+.16*sin((q).x*17.-(q).y*6.+3.*sin((q).y*1.9+(q).x*2.+T*.07)))
vec2 q=r2(.62)*p*(.9+.5*D),E=vec2(.012,0);float a=rasoH(q);vec2 G=vec2(rasoH(q+E.xy)-a,rasoH(q+E.yx)-a)/E.x;
vec3 N=normalize(vec3(-G*.2,1.)),L=normalize(vec3(.55,.45,.7));float d=max(dot(N,L),0.),s=max(dot(N,normalize(L+vec3(0,0,1))),0.),s2=max(dot(N,normalize(vec3(-.75,.1,.7))),0.);
c=mix(B*.1,mix(A,B,.25),d*d*.9)*(.65+.35*smoothstep(-1.5,1.3,a));
c+=mix(A,C,.65)*pow(s,26.)*.6+B*.55*pow(s2,10.)+C*.12*pow(s,120.);c*=1.-.35*dot(p,p);c+=(h(p*37.)-.5)*.014;
#undef rasoH
"# },
Fx { id: "olio", name: "Olio su acqua", over: false, cat: "Astratto", src: r#"vec2 q=p*(1.9+1.3*D)+vec2(T*.012,-T*.01),w=q;
for(int i=1;i<6;i++){float k=float(i);w+=.6/k*sin(k*1.2*w.yx+T*.07*vec2(1,-1.2)+k*vec2(1.7,4.1));}
float a=w.x*1.5+.6*sin(w.y*2.1),b=w.y*1.4-w.x*.5,t=.5+.27*sin(a)+.23*cos(b);vec2 G=vec2(cos(a),-sin(b));
float z=t*3.4+.25*sin(q.x*1.7+q.y)+T*.012;vec3 i3=.5+.5*cos(6.28318*(z+vec3(0,.22,.45)));float y=dot(i3,vec3(.3,.5,.2)),g1=.5+.5*sin(z*6.28318);
vec3 m=mix(mix(B*.55,A,g1),C*.8,.6*pow(.5+.5*sin(z*6.28318-1.3),4.));c=mix(m,mix(vec3(y),i3,.85)*(mix(A,C,.5)+.1),.36);
float k=smoothstep(.17,.36,t);c*=mix(.1,.82,k)*(.74+.4*dot(G,vec2(.5,.6)));
c+=C*.3*pow(max(.5+.5*dot(normalize(G+.001),vec2(.6,.8)),0.),10.)*smoothstep(.3,1.2,length(G))*k;
c+=mix(A,C,.55)*.34*smoothstep(.03,0.,abs(t-.2))+B*.13*(1.-k);c*=1.-.3*dot(p,p);c=max(c,0.)+(h(p*37.)-.5)*.012;"# },
Fx { id: "fili", name: "Fili di luce", over: false, cat: "Astratto", src: r#"c=mix(B*.2,A*.08,u.x)+mix(A,B,.4)*.16*exp(-abs(p.y)*4.);float e=.9/R.y,a=p.x*1.7+T*.1,b=p.x*3.1-T*.13+1.;
vec2 U=vec2(sin(a),cos(a)),V=vec2(sin(b),cos(b)),S=vec2(sin(p.x*2.6-T*.4),cos(p.x*2.6-T*.4));mat2 M=r2(-.035-.1*D),N=r2(-.13),Q=r2(-2.1);float z=.1+.38*(.5+.5*sin(p.x*1.3+T*.06+.6));
for(int i=0;i<16;i++){float k=float(i)/15.,y=.21*U.x+.11*V.x+(k-.5)*z,s=.36*U.y+.34*V.y,d=abs(p.y-y)/sqrt(1.+s*s),l=.5+.5*S.x;l=.14+.86*l*l;
c+=mix(mix(B*1.2,A,min(k*2.,1.)),C,max(k*2.-1.,0.))*l*(.6*smoothstep(e*2.,0.,d)+.0026/(d+.007));U=M*U;V=N*V;S=Q*S;}
for(int i=0;i<5;i++){float k=float(i);vec2 m=vec2(sin(T*.05+k*2.3)*.8,sin(T*.07+k*1.7)*.38);float d=length(p-m),r=.03+.02*k;c+=mix(A,C,k*.2)*.07*smoothstep(r,r*.8,d)*(.5+.5*d/r);}
c=1.-exp(-c*1.1);c+=(h(p*37.)-.5)*.012;"# },
Fx { id: "dune", name: "Dune", over: false, cat: "Astratto", src: r#"float e=1.5/R.y;c=mix(mix(A,C,.35)*.75,B*.45,smoothstep(.02,.5,p.y));c+=mix(A,C,.6)*.35*exp(-length(p-vec2(-.35,.2))*4.5);
for(int i=0;i<5;i++){float k=float(i),s=2.5-.33*k,x=p.x*s+k*2.35+T*(.008+.007*k);
float a=(.1+.035*k)*(.75+.5*D)*(.65+.35*sin(x*.43+k*2.)),j=x+.25*sin(x*1.7+k);float y=.14-.15*k+a*(1.-abs(sin(j)))-a*.3;
float d=y-p.y,g=max(d,0.);float w=j+(1.1*sin(g*13.+k*1.7+x*.4)-1.1*sin(k*1.7+x*.4))*smoothstep(0.,.22,g)-g*1.6;
float v=sin(2.*w),q=smoothstep(.75,.1,abs(sin(w)));float L=smoothstep(-1.,1.,v/mix(1.,.06+g*1.1,q));
vec3 m=mix(mix(B*.2,A*.28,.35),mix(A,C,.42-.07*k),L);m*=mix(1.,.45,smoothstep(0.,.42,g));
m=mix(m,mix(A,C,.3)*.62,.5*exp(-k*.75));m+=C*.14*smoothstep(.012,0.,g)*L;
c=mix(c,m,smoothstep(-e,e,d));}c+=(h(p*37.)-.5)*.02;"# },
Fx { id: "corolla", name: "Corolla", over: false, cat: "Astratto", src: r#"vec2 q=p-vec2(.28,-.16);float e=1.6/R.y;float Z=1.,jt=.63+T*.006;vec2 g1=r2(T*.018+2.*jt-1.25664)*q;mat2 M=r2(-1.25664);
for(int i=0;i<15;i++){if(i==5||i==10)g1=r2(-jt)*g1;float k=14.-float(i),j=i<5?2.:i<10?1.:0.;vec2 z=g1;g1=M*g1;
float L=1.15-.3*j+.05*sin(T*.15+k*2.3),x=z.x/L;if(x<-.05||x>1.4)continue;x=max(x,0.);
float W=(.34+.13*D)*(1.-.22*j),yy=z.y+.05*sin(x*3.+k)*x,r=x*(1.-x*x*x),w=W*sqrt(max(r,0.)),gx=W*W*(1.-4.*x*x*x)/L,d=(yy*yy-W*W*r)/(length(vec2(2.*yy,gx))+.002);if(d>.1)continue;float v=clamp(yy/(w+.002),-1.,1.);
float sh=1.-.6*smoothstep(.09,-.03,d)*smoothstep(0.,.15,z.x)*smoothstep(1.4,1.05,x);if(d>e){Z*=sh;continue;}
vec3 m=mix(mix(B*.22,A,smoothstep(.0,.75,x)),mix(A,C,.6),smoothstep(.55,1.05,x+.14*v));
m*=.5+.42*smoothstep(-1.1,1.,v)+.07*sin(v*9.+x*3.)*(1.-x);m*=.84+.16*smoothstep(0.,.08,abs(v));m+=C*.2*smoothstep(-.016,-.002,d);
m=mix(m,B*.6,.18*(2.-j));float y=smoothstep(e,-e,d)*smoothstep(0.,.02,x);c+=m*y*Z;Z*=sh*(1.-y);if(Z<.004)break;}c+=mix(B*.2,A*.12,u.x)*Z;
c*=1.-.55*exp(-dot(q,q)*60.);c*=.92;c+=(h(p*37.)-.5)*.012;"# },
Fx { id: "prisma", name: "Luce di prisma", over: false, cat: "Astratto", src: r#"c=mix(B*.34,B*.1,length(p))+A*.05*u.y;vec3 X=vec3(0);
for(int i=0;i<5;i++){float k=float(i),a=-.16-.17*k+.05*sin(T*.07+k*2.);vec2 q=r2(a)*(p-vec2(-.5*R.x/R.y-.3+.04*k,.55-.01*k));if(q.x<0.)continue;
float w=.02+q.x*(.07+.07*D+.02*sin(k*3.)),x=q.y/w+.18*sin(q.x*2.3+T*.11+k*1.7);if(abs(x)>1.)continue;
float m=smoothstep(-1.,-.5,x)*smoothstep(1.,.5,x)*smoothstep(0.,.2,q.x)*1.1/(1.+q.x*.9);
m*=.5+.5*n(vec2(x*4.+k*7.,q.x*.7-T*.06));
vec3 s=clamp(vec3(1.3-abs(x+.6)*2.,1.2-abs(x)*2.,1.3-abs(x-.6)*2.),0.,1.);
vec3 b=x<0.?mix(A,C,smoothstep(-.9,.1,x)):mix(C,mix(B,A,.25)*1.3,smoothstep(-.1,.8,x));
X+=mix(b,s*(.35+.65*mix(A,C,.5)),.45)*m;}
c+=X*.85;vec2 q=r2(.5)*p;float t=fract(q.x*.9+.2+T*.005),z=fract((r2(-.9)*p).x*.7+.1-T*.004),e=2./R.y;t=mix(t,1.-t/e,step(t,e));z=mix(z,1.-z/e,step(z,e));c*=.8+.35*t;c*=.88+.22*z;c=1.-exp(-c*1.3);c+=(h(p*37.)-.5)*.012;"# },
Fx { id: "cubi", name: "Cubi isometrici", over: false, cat: "Geometrico", src: r#"
#define cubiH(z) (n((z)*.34+vec2(T*.09,-T*.06))*(1.5+1.2*D)+.34*h(z))
float S=7.6,M=1.84+1.2*D,e=S*1.2/R.y;vec3 r=normalize(vec3(-1,-.9,-1)),X=vec3(.7071,0,-.7071),Y=cross(X,r);
for(int a=0;a<2;a++){vec2 z=p+(float(a)-.5)*vec2(.55,.35)/R.y;vec3 P=X*z.x*S+Y*z.y*S+vec3(T*.06,0,-T*.035);P+=r*((M-P.y)/r.y);
vec2 id=floor(P.xz);float t=0.,sd=0.,H=0.,fc=0.;vec3 Q=P;
for(int i=0;i<10;i++){vec2 k=(id-P.xz)/r.xz;float tn=min(k.x,k.y);H=cubiH(id);if(P.y+r.y*t<H){fc=sd;Q=P+r*t;break;}if(P.y+r.y*tn<H){fc=3.;Q=P+r*((H-P.y)/r.y);break;}
t=tn;if(k.x<k.y){id.x-=1.;sd=1.;}else{id.y-=1.;sd=2.;}}
vec2 l=Q.xz-id;float w=h(id+3.7),G=clamp(H/M,0.,1.),dp=H-Q.y;vec3 v,m=mix(mix(B*.8,A,smoothstep(.15,.62,G)),mix(A,C,.6),smoothstep(.55,.9,G));
if(fc>2.5){vec2 b=min(l,1.-l);v=m*(.68+.2*w+.1*(l.x+l.y))*(.5+.6*G);v+=C*.26*smoothstep(.05+e,.02,min(b.x,b.y))*G;
v*=1.-.55*exp(-l.x*4.)*smoothstep(0.,.6,cubiH((id-vec2(1,0)))-H)-.55*exp(-l.y*4.)*smoothstep(0.,.6,cubiH((id-vec2(0,1)))-H);}
else{float x=fc<1.5?l.y:l.x;v=m*(fc<1.5?.46:.2)*exp(-dp*.95)*(.8+.35*x);v+=mix(A,C,.5)*.2*G*smoothstep(.045+e,.01,dp);v*=.65+.35*smoothstep(0.,.05,min(x,1.-x));}
c+=v*.5;}
c*=1.-.35*dot(p,p);c+=(h(p*37.)-.5)*.012;
#undef cubiH
"# },
Fx { id: "trigono", name: "Tunnel triangoli", over: false, cat: "Geometrico", src: r#"float t=T*.16,f0=fract(t),I=floor(t),e=1.4/R.y;float Z=1.;vec2 o1=vec2(sin(T*.11),cos(T*.09))*.1;
float st=.14*(.5+D);mat2 M=r2(st),N=r2(I*st+.25*sin(T*.07));
for(int i=0;i<9;i++){float k=float(i),z=k+1.-f0,w=I+k,s=2.3/(z+.35);vec2 q=N*(p-o1*(z/(z+4.)))/s;N=M*N;
vec2 a=vec2(abs(q.x)*.866+q.y*.5,-q.y);float g1=max(.16-abs(a.x-a.y),0.)/.16,u1=max(a.x,a.y)+g1*g1*.04-.3,d=u1*s;if(u1<-.16)continue;
float F=1./(1.+z*z*.035),x=max(u1,0.),y=abs(u1-.014),u2=abs(fract(w*.13+.1)-.5)*2.;vec3 m=u2<.5?mix(mix(A,B,.45),A,u2*2.):mix(A,mix(A,C,.75),u2*2.-1.);
vec3 l=mix(B*.13,m*.5,1./(1.+x*x*60.+x*3.))*(.55+.45*clamp(q.y+q.x*.5+.5,0.,1.));l+=mix(m,C,.35)*(.75*smoothstep(.016,.004,y)+.22/(1.+y*y*3000.));
float j=clamp(1.+u1/.16,0.,1.);float a1=smoothstep(-e,e,d)*clamp((z-.1)*4.,0.,1.)*clamp(9.-z,0.,1.),g2=step(d,0.)*j*j;c+=Z*(l*F*a1+(1.-a1)*m*.22*F*g2*j);Z*=(1.-a1)*(1.-.35*g2);if(Z<.004)break;}c+=(mix(A,C,.5)*.55*exp(-dot(p,p)*26.)+B*.1)*Z;
c+=(h(p*37.)-.5)*.012;"# },
Fx { id: "mosaico", name: "Mosaico di vetro", over: false, cat: "Geometrico", src: r#"
#define mosaicoP(b) (.5+.34*sin(T*.22+h(b)*vec2(41.,67.)))
float S=3.2+2.6*D;vec2 q=p*S+vec2(T*.05,T*.02),i0=floor(q),f0=fract(q),mr=vec2(0),mg=vec2(0);float md=8.;
for(int j=0;j<3;j++)for(int i=0;i<3;i++){vec2 g1=vec2(float(i),float(j))-1.,r=g1+mosaicoP(i0+g1)-f0;float d=dot(r,r);if(d<md){md=d;mr=r;mg=g1;}}
float ed=8.;vec2 en=vec2(0);
for(int j=0;j<13;j++){vec2 g1=j<9?vec2(mod(float(j),3.)-1.,floor(float(j)/3.)-1.):j<10?vec2(2,0):j<11?vec2(-2,0):j<12?vec2(0,2):vec2(0,-2);if(j==4)continue;g1+=mg;vec2 r=g1+mosaicoP(i0+g1)-f0,z=normalize(r-mr);float d=dot(.5*(mr+r),z);if(d<ed){ed=d;en=z;}}
vec2 id=i0+mg;float w=h(id+2.1),v=h(id+8.3);vec2 L=vec2(sin(T*.13)*.7,cos(T*.1)*.35);float li=exp(-dot(p-L,p-L)*2.2);
vec3 m=w<.45?mix(B,A,w*1.6):w<.85?A*(.6+w*.5):mix(A,C,.65);
c=m*(.24+.3*v+.62*li)*(.72+.35*dot(-mr,vec2(.5,.8)));c*=.92+.1*sin(dot(q,vec2(3.,4.))+w*20.+sin(q.x*5.));
float bv=smoothstep(.16,.05,ed);c+=m*bv*dot(en,vec2(.55,.8))*.34+C*.28*bv*pow(max(dot(en,vec2(.55,.83)),0.),6.)*(.3+li);
float e=S*1.5/R.y,ln=smoothstep(.028+e,.028-e*.3,ed);c=mix(c,mix(B*.14,mix(A,C,.6),.14+.75*li*li),ln);c+=mix(A,C,.5)*.3*exp(-ed*16.)*li;c*=1.-.3*dot(p,p);c+=(h(p*37.)-.5)*.012;
#undef mosaicoP
"# },
Fx { id: "topografia", name: "Curve di livello", over: false, cat: "Geometrico", src: r#"
#define topoH(q) (n(q)*.62+n((q)*2.1+7.3)*.27+n((q)*.5+2.)*.5)
vec2 q=p*2.1+vec2(T*.022,T*.012);q+=.28*sin(q.yx*1.9+T*vec2(.06,-.05));float e=.014,a=topoH(q);vec2 G=vec2(topoH(q+vec2(e,0))-a,topoH(q+vec2(0,e))-a)/e;
float N=13.+13.*D,v=a*N-T*.05,w=length(G)*N*2.1/R.y+.0001;float d=abs(fract(v-.5)-.5)/w;float id=floor(v+.5),I=step(mod(id,5.),.5);
float ln=smoothstep(1.3+.7*I,.3+.7*I,d)*smoothstep(.0,.6,length(G)*.9);
float z=smoothstep(.35,1.05,a),s=.5+.5*dot(normalize(vec3(-G*.55,1.)),normalize(vec3(-.6,.7,.5)));
float st=(floor(v)+.5+T*.05)/N;st=smoothstep(.35,1.05,mix(a,st,.75));
c=mix(mix(B*.3,B*.75,smoothstep(0.,.45,st)),mix(A*.75,mix(A,C,.3)*.8,smoothstep(.7,1.,st)),smoothstep(.35,.85,st))*(.25+.85*s);
c*=1.12*(.86+.14*smoothstep(0.,.35,fract(v)));c=mix(c,mix(A,C,.4+.6*z)*(.5+.5*z),ln*(.34+.4*I));c*=1.-.35*dot(p,p);c+=(h(p*37.)-.5)*.012;
#undef topoH
"# },
Fx { id: "puntini", name: "Onda di punti", over: false, cat: "Geometrico", src: r#"vec2 g1=p-vec2(.15*sin(T*.05),.17);c=mix(B*.34,B*.08,smoothstep(0.,.5,abs(g1.y)))+A*.26*exp(-dot(g1,g1*vec2(.7,7.))*3.)+B*.16*smoothstep(.1,-.5,p.y);float fl=fract(T*.16),I=floor(T*.16),am=.05+.06*D;
for(int i=0;i<25;i++){float k=25.-float(i)-fl,s=1./(.62+k*.155),yb=.235-.43*s;if(abs(p.y-yb)>(am*1.75+.035)*s)continue;float w=I+25.-float(i),x=p.x/s*6.5,a=floor(x)+.5;
float y1=sin(a*.31+T*.33+.6*sin(w*.21))+.7*sin(w*.35-T*.2+a*.13);
vec2 q=vec2((x-a)/6.5*s,p.y-yb-am*y1*s);float d=length(q);if(d>.036*s+.01)continue;float r=.0165*s*(.78+.22*y1),F=smoothstep(25.,15.,k)*smoothstep(0.,2.5,k);
vec3 m=mix(mix(B*1.5,A,smoothstep(-1.5,.3,y1)),C,smoothstep(.3,1.6,y1));float bl=.9/R.y+.008*smoothstep(6.,0.,k),gl=max(1.-d/(.035*s),0.);
c+=m*F*(smoothstep(r+bl,r-bl,d)*(.5+.4*s)*(.7+.3*clamp(q.y/r+.5,0.,1.))+.3*gl*gl*smoothstep(-.6,1.5,y1));}c=1.-exp(-c*1.3);c+=(h(p*37.)-.5)*.012;"# },
Fx { id: "corridoio", name: "Corridoio neon", over: false, cat: "Geometrico", src: r#"vec2 o1=vec2(sin(T*.09)*.1,.03+.02*sin(T*.12)),q=p-o1;vec2 W=vec2(.62,.36);vec2 t2=W/(abs(q)+.0001);float t=min(t2.x,t2.y),fl=step(t2.y,t2.x),z=t+T*.28;
vec2 P=q*t;float fw=fract(z*.5),id=floor(z*.5),F=exp(-t*.17);float x=fl>.5?P.x/W.x:P.y/W.y;
float dz=min(fw,1.-fw)*2.;vec3 k=mix(pal(z*.085),C,.15);
c=mix(B*.16,A*.06,.5)*F;c+=k*(.36*exp(-dz*3.2)+.15*exp(-dz*12.))*F*(.65+.35*abs(x));
float flr=fl*step(q.y,0.);float tl=max(smoothstep(.47,.5,abs(fract(P.x*4.)-.5)),smoothstep(.47,.5,abs(fract(z*2.)-.5)));c*=1.-.35*tl*exp(-t*.3)*(1.-flr*.4);c*=.75+.25*smoothstep(0.,.12,1.-abs(x));
c+=flr*k*.55*exp(-dz*1.6)*F*(.55+.45*n(vec2(P.x*26.,z*3.)));
vec3 G=vec3(0);float f0=fract(T*.14),I=floor(T*.14);
for(int i=0;i<9;i++){float j=float(i)+1.-f0,s=1./(j*2.);vec2 d2=abs(q)-W*s*.94;float d=abs(length(max(d2,0.))+min(max(d2.x,d2.y),0.)-.012*s*0.);vec3 m=mix(pal((I+j+f0)*.17),C,.15);float a=exp(-j*.34)*smoothstep(0.,.9,j)*clamp(9.-j,0.,1.);
float r=.011*s;G+=a*(mix(m,vec3(1),.4)*1.1*smoothstep(r+1.3/R.y,r*.4,d)+m*(.3+.5*D)*.012/(d+.02)*smoothstep(.45,.0,d));}
c+=G;c+=mix(A,C,.5)*.3*exp(-length(q)*13.);c=1.-exp(-c*1.25);c+=(h(p*37.)-.5)*.012;"# },
Fx { id: "origami", name: "Origami", over: false, cat: "Geometrico", src: r#"float S=3.1+2.4*D;vec2 q=r2(.35)*p*S+vec2(T*.035,-T*.02);q+=.22*sin(q.yx*.9+vec2(1.,2.3));vec2 s=q+(q.x+q.y)*.366,i0=floor(s),f0=s-i0;
vec2 o1=f0.x>f0.y?vec2(1,0):vec2(0,1);vec2 a=i0,b=i0+o1,d=i0+1.;
#define origamiH(z) (.5+.34*sin(T*.22+6.2831*h(z))+.25*sin(z.x*.8+z.y*.55+T*.1))
float ha=origamiH(a),hb=origamiH(b),hd=origamiH(d);vec2 e1=o1-dot(o1,vec2(1))*.2113,e2=vec2(1)-.4226;
vec3 N=normalize(cross(vec3(e1,(hb-ha)*.62),vec3(e2,(hd-ha)*.62)));if(N.z<0.)N=-N;
float l=dot(N,normalize(vec3(-.55,.6,.58))),l2=max(dot(N,normalize(vec3(.8,-.3,.4))),0.);
float wd=min(f0.x,f0.y),wa=1.-max(f0.x,f0.y),wb=abs(f0.x-f0.y);float H=ha*wa+hb*wb+hd*wd,ed=min(wd,min(wa,wb));
float g1=.5+.5*sin(dot(p,vec2(1.3,1.))+T*.05);vec3 m=mix(mix(B,A,smoothstep(.15,.75,g1+.25*(h(a+o1*.5)-.5))),mix(A,C,.5),smoothstep(.75,1.15,l)*.9);
c=m*(.12+.82*smoothstep(-.1,1.05,l))+mix(B,A,.3)*.35*l2*l2;c*=.72+.4*H;c+=C*.13*smoothstep(.02+2.*S/R.y,.0,ed)*smoothstep(.3,.9,l);c*=1.-.12*smoothstep(.12,0.,ed);
c*=1.-.35*dot(p,p);c+=(h(p*37.)-.5)*.016;
#undef origamiH
"# },
Fx { id: "tramonto", name: "Tramonto synth", over: false, cat: "Retro", src: r#"float e=1.5/R.y,Y=-.15;vec2 q=p;float wt=step(p.y,Y),dz=max(Y-p.y,0.);if(wt>.5){q.y=2.*Y-p.y*1.;q.y=Y+dz*1.15;q.x+=sin(.9/(dz+.02)+T*.9)*.018*(.3+dz*3.)+sin(p.y*90.+T*1.3)*.004;}
float v=(q.y-Y)/.65;c=mix(mix(A,C,.35)*.8,mix(A,B,.6)*.62,smoothstep(0.,.35,v));c=mix(c,B*.22,smoothstep(.25,.95,v));
vec2 s=q-vec2(.12,Y+.15);float r=length(s),m=smoothstep(.25+e,.25-e,r);float y=(s.y+.25)/.5,st=fract(y*9.-T*.04),th=.72*(1.-y)+.02;m*=mix(1.,smoothstep(th-.06,th+.02,abs(st-.5)*2.),smoothstep(.8,.62,y));
c+=A*.38*exp(-max(r-.2,0.)*5.5);c=mix(c,mix(A*.95,C*.97,smoothstep(.1,.95,y)),m);
for(int i=0;i<4;i++){float k=float(i);float yy=Y+.1+.085*k,x=q.x+k*.7+T*.006*(k+1.);float w=.012*smoothstep(.35,.8,n(vec2(x*2.1,k*5.)))*(1.+.4*sin(x*14.+k));c=mix(c,mix(B*.5,A*.6,.35),.8*smoothstep(w+e,w-e*2.,abs(q.y-yy))*step(.001,w));}
float hl=Y+.05*n(vec2(q.x*2.2+4.,1.))+.018*n(vec2(q.x*9.,3.))-.012;c=mix(c,mix(B*.3,A*.3,.4),smoothstep(e,-e,q.y-hl)*step(abs(wt-.0),2.));
if(wt>.5){c*=.62-.5*dz;c+=C*.22*smoothstep(.7,1.,sin(.9/(dz+.02)+T*.9+sin(p.x*7.)))*exp(-abs(p.x-.12)*4.)*smoothstep(0.,.04,dz);}c+=mix(A,C,.5)*.3*exp(-abs(p.y-Y)*120.);
float pm=0.;for(int i=0;i<3;i++){float k=float(i);float bx=i==0?-.72:i==1?-.52:.78,H=i==0?.66:i==1?.46:.58,bd=i==2?-.13:.1;
float t=(p.y+.52)/H;float cx=bx+bd*t*t+.006*sin(T*.5+k)*t;if(t<1.02)pm=max(pm,smoothstep(e,-e,abs(p.x-cx)-.011*(1.25-.5*t)-.0015*sin(t*90.)));
vec2 z=p-vec2(bx+bd+.006*sin(T*.5+k),-.52+H);if(dot(z,z)>.09)continue;
for(int j=0;j<9;j++){float g1=float(j),sg=mod(g1,2.)*2.-1.,f0=floor(g1*.5);float L=.25-.018*f0+.02*h(g1+k*9.),x=z.x*sg;if(x<0.||x>L)continue;float X=x/L,rs=1.25-.62*f0+.2*h(g1*3.+k);
float yr=(rs*X-(1.15+.25*sin(T*.6+g1+k*2.)*.25+.12*f0)*X*X)*L*.95;float hg=(.055+.02*D)*sin(3.14159*min(X*1.02,1.))*(.55+.45*abs(fract(x*62.)-.5)*2.)+.003*(1.-X);float d=z.y-yr;
pm=max(pm,smoothstep(.002+e,0.,d)*smoothstep(-hg-e,-hg+e,d));}}
c=mix(c,B*.07,pm);c*=.965+.035*sin(g.y*6.28318/max(3.,floor(R.y/200.)));c+=(h(p*37.)-.5)*.02;"# },
Fx { id: "oscillo", name: "Oscilloscopio", over: false, cat: "Retro", src: r#"vec2 q=p*(1.+.12*dot(p,p));vec3 k=mix(vec3(.2,1.,.5),A,.5),w=mix(k,C,.6);float e=1.5/R.y;
c=mix(B,k,.35)*.3*(1.-.8*dot(p,p));vec2 a=abs(fract(q*8.+.5)-.5)/8.;vec2 b=abs(fract(q*40.+.5)-.5)/40.;
float tk=max(smoothstep(e,0.,b.x)*step(abs(q.y),.01),smoothstep(e,0.,b.y)*step(abs(q.x),.01));c+=k*(.1*smoothstep(e,0.,min(a.x,a.y))+.2*tk+.09*smoothstep(e*1.5,0.,min(abs(q.x),abs(q.y))));
vec2 S=vec2(.68,.37),F=vec2(3,2),o1=vec2(T*.1,T*.037+.6),x=q/S,z=asin(clamp(x,-.9999,.9999)),ex=max(abs(x)-1.,0.)*S;float lt=0.,hd=T*.09;
for(int i=0;i<10;i++){float j=float(i),sg=mod(j,2.);bool X=i<6;float n0=X?floor(j*.5):floor((j-6.)*.5),th=X?z.x:z.y;th=(sg>.5?3.14159-th:th)+6.28318*n0;
float t=X?(th-o1.x)/3.:(th-o1.y)/2.;vec2 A1=F*t+o1,P=S*sin(A1),V=S*F*cos(A1);float d=abs(X?(q.y-P.y)*V.x:(q.x-P.x)*V.y)/(length(V)+.0001);d=length(vec2(d,X?ex.x:ex.y));
float ag=fract(hd-t/6.28318),it=.26+.9*(1.-ag)*(1.-ag)*(1.-ag)*smoothstep(0.,.012,ag);float cv=X?abs(V.x)/(abs(V.y)+.07):abs(V.y)/(abs(V.x)+.07);lt=max(lt,it*smoothstep(.3,.7,cv)*(.75*smoothstep(.0028+e,.001,d)+.0042/(d+.011)*smoothstep(.13,0.,d)));}
c+=k*lt*(.75+.5*D)+w*smoothstep(.4,1.2,lt)*.7;c=1.-exp(-c*1.25);
c*=.94+.06*sin(g.y*6.28318/max(3.,floor(R.y/220.)));c*=1.-.7*smoothstep(.45,1.15,length(p*vec2(.8,1.25)));vec2 r=p-vec2(-.45,.42);c+=C*.05*smoothstep(.5,0.,length(r*vec2(.8,2.4)));c+=(h(p*37.)-.5)*.012;"# },
Fx { id: "cittapixel", name: "Città pixel", over: false, cat: "Retro", src: r#"float s=max(1.,floor(R.y/112.));vec2 q=(floor((g-.5*R)/s)+.5);float H=R.y/s,wy=-.34*H,rf=step(q.y,wy);vec2 z=q;if(rf>.5){z.y=2.*wy-q.y;z.y=floor(z.y)+.5;}float zx=(g.x-.5*R.x)/s+rf*1.1*sin(q.y*1.3+T*.9);z.x=floor(zx)+.5;
float v=z.y/H+.34;vec2 bq=floor(z);float by=fract(bq.x*.25+floor(bq.y*.5)*floor(bq.y*.5)*.0+mod(bq.y,2.)*.5)*.5+.25*mod(floor(bq.y*.5)+bq.x,2.);
float sk=floor(clamp(v*1.25,0.,1.)*7.+by)/7.;c=mix(mix(A,C,.2)*.62,mix(A,B,.7)*.4,smoothstep(0.,.45,sk));c=mix(c,B*.16,smoothstep(.35,1.,sk));
vec2 mo=z-vec2(.3*H,.24*H);float r=length(mo)/H;c+=mix(A,C,.5)*(floor(3.*exp(-max(r-.1,0.)*9.)+by)/3.)*.17;if(r<.1){float cr=n(mo*.33+4.);c=mix(C,mix(A,C,.5),step(.55,cr+.02))*(.8+.1*step(0.,mo.x+mo.y));}
vec2 si=floor(z/7.);float sr=h(si);if(sr>.72&&r>.13){vec2 sp=floor(vec2(h(si+2.),h(si+5.))*6.);if(all(equal(floor(z-si*7.),sp)))c+=C*(.35+.3*sin(T*1.1+sr*80.))*smoothstep(.2,.5,v);}
for(int i=0;i<4;i++){float k=float(i),sp=(.35+.55*k*k*.5)*1.6,bw=9.+3.*k;vec2 y=vec2(floor(zx+T*sp+k*531.)+.5,z.y-wy);float id=floor(y.x/bw),x=y.x-id*bw,hh=floor((.5-.105*k+(.3-.03*k)*(h(vec2(id,k+1.))-.42))*H*.72),gp=step(.6,h(vec2(id,k+9.)))*2.;
float tw=step(.55,h(vec2(id,k+4.)))*step(bw*.3,x)*step(x,bw*.68)*floor(3.+4.*h(vec2(id,2.)));float an=step(.7,h(vec2(id,k+6.)))*step(abs(x-bw*.5),.55)*9.;
if(y.y<max(hh+max(tw,0.),step(.5,an)*(hh+tw+an))&&x>gp*.5){vec3 w=mix(mix(mix(A,B,.6)*.42,B*.3,k/3.),B*.05,k/3.4);c=w*(1.+.25*step(x,1.5+gp));c+=mix(A,B,.4)*.1*smoothstep(.3*H,0.,y.y)*(1.-k*.2);
vec2 wi=floor(vec2(x/3.,y.y/4.)),wl=vec2(x,y.y)-wi*vec2(3,4);float wr=h(wi+vec2(id*7.+k*13.,id*3.));
if(y.y<hh-1.5&&wl.x>=1.&&wl.y>=1.3&&x<bw-.8&&wr<.16+.36*D){float on=smoothstep(-.9,-.6,sin(T*.13*(1.+wr)+wr*300.));c=mix(c,(wr<.12?C*.95:mix(A,C,.4+.4*fract(wr*37.)))*(.45+.17*k),on);}}}
if(rf>.5){c=c*.36+B*.06;c+=C*.07*step(.93,h(vec2(floor(q.x/5.+floor(T*.0)),q.y)));}c*=1.-.25*dot(p,p);"# },
Fx { id: "scacchiera", name: "Vaporwave", over: false, cat: "Retro", src: r#"float e=1.5/R.y,Y=-.04;
#define vapS(y) mix(mix(C,A,.45)*.72,mix(A,B,.75)*.55,smoothstep(0.,.5,y))
#define vapK(P,w) (.5+.5*clamp((abs(fract((P).x*.5)-.5)-.25)*4./(w),-1.,1.)*clamp((abs(fract((P).y*.5)-.5)-.25)*4./(w),-1.,1.))
c=vapS(p.y-Y);vec2 s=p-vec2(0,.13);float r=length(s);
float R1=abs(r-.335);c+=mix(A,C,.5)*(.55*smoothstep(.006+e,.004,R1)+.16*exp(-R1*26.));c+=A*.16*smoothstep(.335,.1,r);
float tz=T*.22;if(p.y<Y){float z=.17/(Y-p.y);vec2 P=vec2(p.x*z*4.,z*4.+tz*4.);float w=min(.02+z*z*14./R.y,6.),k=vapK(P,w);k=mix(k,.5,smoothstep(.6,3.,w));
vec3 a=mix(B*.28,mix(A,C,.62)*.72,k);c=mix(a,vapS(0.)*.8,1.-exp(-z*.16));c*=.55+.45*smoothstep(.0,.5,length((p-vec2(0,-.27))*vec2(1.,2.6)));
vec2 m=vec2(p.x,2.*Y-p.y-.0)-vec2(0,.13);c+=mix(A,C,.5)*.13*exp(-abs(length(m)-.335)*22.);}
else{float d=smoothstep(.012,0.,p.y-Y);c+=C*.12*d;}
float pf=0.;for(int i=0;i<6;i++){float j=float(i),k=6.-j-fract(tz),zz=.55+k*.55,x=abs(p.x),cx=.62/zz+.0,w=.06/zz,d=(x-cx);float fy=Y-.17/zz,ty=Y+.5/zz;
if(k<.22)continue;float fd=smoothstep(.22,.42,k)*clamp(6.-k,0.,1.),b=smoothstep(e,-e,abs(d)-w*(.8+.05*cos(d/w*16.)))*smoothstep(-e,e,p.y-fy)*smoothstep(e,-e,p.y-ty);
float cp=smoothstep(e,-e,abs(d)-w*1.25)*max(smoothstep(e,-e,abs(p.y-ty+w*.2)-w*.24),smoothstep(e,-e,abs(p.y-fy-w*.15)-w*.2));
float v=clamp(d/w*sign(p.x),-1.,1.);vec3 m=mix(B*.35,mix(A,C,.55)*.85,smoothstep(1.,-.7,v))*(.86+.14*cos(d/w*16.)*(1.-cp));m+=A*.2*smoothstep(.5,1.,v);m=mix(m,vapS(.05),1.-exp(-zz*.2));c=mix(c,m,max(b,cp)*fd);
float rb=smoothstep(w*1.2,w*.5,abs(d))*smoothstep(fy-.5/zz,fy,p.y)*step(p.y,fy);c=mix(c,m*.8,rb*.28*fd);}
s=p-vec2(0,.13+.014*sin(T*.5));r=length(s)/.19;if(r<1.02){vec3 N=vec3(s/.19,sqrt(max(1.-r*r,0.))),v=reflect(normalize(vec3(s*.6,-1)),N);vec3 m=vapS(v.y*.8);
if(v.y<0.){vec2 P=vec2(v.x,v.z)/(-v.y)*2.2;float w=.08+.016*dot(P,P);P.y-=tz*4.;w=min(w,6.);m=mix(mix(B*.25,mix(A,C,.6)*.7,mix(vapK(P,w),.5,smoothstep(1.,4.,w))),vapS(0.),smoothstep(-.3,0.,v.y));}
m*=.62+.3*N.y;m+=mix(A,C,.4)*.55*pow(1.-N.z,3.);m+=C*.8*smoothstep(.93,.99,dot(N,normalize(vec3(-.45,.6,.65))));c=mix(c,m,smoothstep(1.+e*5.,1.-e*5.,r));}
c*=.97+.03*sin(g.y*6.28318/max(3.,floor(R.y/200.)));c+=(h(p*37.)-.5)*.014;
#undef vapS
#undef vapK
"# },
Fx { id: "catodico", name: "Tubo catodico", over: false, cat: "Retro", src: r#"float as=R.x/R.y;vec2 q=p*vec2(1./as,1.)*2.;q*=1.02+.07*dot(q.yx,q.yx)*vec2(1.,1.);vec2 m=abs(q)-vec2(.94,.92)+.12;float d=length(max(m,0.))+min(max(m.x,m.y),0.)-.12;
float y=q.y+.0,x=q.x+.03*sin(y*3.+T*.35)+.012*sin(y*11.-T*.8)*(1.+D);float k=(x*.5+.5)*7.+T*.07,id=floor(k),f0=fract(k);float a=smoothstep(.72,1.,f0);
vec3 b0=pal(id*.29+.03)*(.55+.45*h(id+2.)),b1=pal((id+1.)*.29+.03)*(.55+.45*h(id+3.));vec3 b=mix(b0,b1,a);
float z=smoothstep(-.52,-.42,y);b=mix(mix(B*.3,pal(x*.6+T*.02)*.8,.5+.5*sin(x*5.-T*.2)),b,z);b*=.8+.25*sin(y*2.2+T*.25)+.1*sin(k*6.283);
b*=1.+.28*smoothstep(.35,0.,abs(fract(y*.5-T*.05)-.5));
float s=max(3.,floor(R.y/170.));b*=.72+.28*sin(g.y*6.28318/s);vec3 t=.5+.5*cos(6.28318*(g.x/max(3.,floor(R.y/240.)*1.5)+vec3(0,.333,.667)));b*=mix(vec3(1),t*1.5,.28);
b*=(1.-.5*dot(q,q)*.5)*1.12;b+=C*.1*smoothstep(.5,-.3,length((q-vec2(-.5,.62))*vec2(.8,1.6)));
vec3 o1=mix(B*.13,B*.3,smoothstep(1.2,-1.,q.y));o1+=pal((q.x*.5+.5)*7.*.29+T*.02)*.22*exp(-max(d,0.)*14.)+C*.06*smoothstep(.012,0.,abs(d-.035))*(.5+.5*q.y);
c=mix(b,o1*smoothstep(-.02,.05,d+.02),smoothstep(-.006,.006,d));c+=b*.0+(h(p*37.)-.5)*.014;"# },
Fx { id: "insegna", name: "Insegna a LED", over: false, cat: "Retro", src: r#"float bz=1.+.22*p.x*p.x;vec2 q=vec2(p.x*(1.+.1*p.x*p.x),p.y*bz);float N=22.+16.*D;vec2 z=q*N,id=floor(z)+.5,l=z-id;vec2 w=id/N;
float a=length(w*vec2(1.,1.15)-vec2(.45*sin(T*.1),.1*cos(T*.13))),v=sin(a*15.-T*.9+1.2*sin(w.x*3.+T*.15));float b=sin(w.x*5.+w.y*8.+T*.5+1.5*sin(w.y*4.-T*.2));
float i=smoothstep(-.25,.95,v)*.75+.45*smoothstep(.2,1.,b);i=clamp(i,0.,1.);vec3 k=mix(mix(B*1.1,A,smoothstep(.1,.6,i)),C,smoothstep(.65,1.,i)*.85);
float d=length(l),e=N*1.3/R.y,r=.3+.1*i;float m=smoothstep(r+e,r-e,d);c=B*.07+mix(A,B,.5)*.02;c+=B*.16*smoothstep(.36+e,.36-e,d)*(.6+.8*l.y);
c+=k*i*(m*(.62+.5*(1.-d/r*.8))+.3*exp(-d*d*6.));c+=C*.08*smoothstep(.12,0.,length(l-vec2(-.1,.13)));float g1=sin(length(q*vec2(1.,1.15)-vec2(.45*sin(T*.1),.1*cos(T*.13)))*15.-T*.9+1.2*sin(q.x*3.+T*.15));c+=mix(A,B,.3)*.1*smoothstep(-.2,1.,g1);
c*=1.-.55*dot(p,p)*.8;c+=(h(p*37.)-.5)*.012;"# },
Fx { id: "arcade", name: "Spazio arcade", over: false, cat: "Retro", src: r#"float s=max(1.,floor(R.y/112.)),H=R.y/s;vec2 q=floor((g-.5*R)/s)+.5;vec2 b=floor(q);float by=fract(b.x*.5+mod(b.y,2.)*.75)*.25*1.;vec2 b2=floor(b*.5);by=fract(b.x*.5+b.y*b.y*.75)+.25*fract(b2.x*.5+b2.y*b2.y*.75);
vec2 w=q/H;float nb=f(w*2.2+vec2(T*.012,3.));float nl=floor(smoothstep(.35,.85,nb+.12*w.y)*4.+by)/4.;c=B*.14+mix(B,A,smoothstep(.3,.9,nb)*.8)*nl*.42;
for(int i=0;i<4;i++){float k=float(i),z=11.+5.*k;vec2 y=vec2(floor((g.x-.5*R.x)/s+T*(1.5+2.6*k*k*.6+2.*k))+.5,q.y+k*37.),j=floor(y/z);float r=h(j+k*3.1);if(r<.35+.5*D){vec2 o1=floor(vec2(h(j+1.3),h(j+4.7))*(z-4.))+2.,l=floor(y-j*z)-o1;float t=.6+.4*sin(T*(.8+r)+r*60.);
float a=step(abs(l.x)+abs(l.y),.5)+(k>2.5?.45*step(abs(l.x)+abs(l.y),1.5):0.);if(k>1.5)a=max(a,step(abs(l.y),.5)*step(0.,l.x)*step(l.x,2.+2.*k)*(.35-.04*l.x));c+=mix(mix(A,C,.5),C,fract(r*7.))*a*t*(.28+.2*k);}}
vec2 P=vec2(.4,.06)*H,l=q-P;float rr=.27*H,r=length(l);vec2 rg=r2(-.35)*l;rg.y*=3.6;float R2=length(rg)/rr;float ri=step(1.32,R2)*step(R2,1.95)*(1.-.75*step(1.6,R2)*step(R2,1.68));float fr=step(rg.y,0.);
vec3 rc=mix(A,C,.55)*(.5+.35*step(.5,fract(R2*7.)*.6+by*.5))*(.62+.3*step(-.2,-l.x/rr+by*.4));
c+=mix(A,B,.3)*.3*floor(exp(-max(r/rr-1.,0.)*3.5)*4.+by)/4.;if(ri>.5&&fr<.5)c=rc*.8;
if(r<rr){vec3 N=vec3(l/rr,sqrt(max(1.-r*r/rr/rr,0.)));vec2 u1=r2(-.35)*N.xy;float lo=atan(u1.x,N.z)*1.6+T*.05;float tx=n(vec2(lo*1.6,u1.y*7.))*.5+n(vec2(lo*4.+3.,u1.y*13.))*.3+.25*sin(u1.y*15.+n(vec2(lo*2.,u1.y*3.))*3.);
float li=clamp(dot(N,normalize(vec3(-.62,.5,.55))),0.,1.);float q4=floor(li*4.2+by*.95)/4.;vec3 m=mix(mix(B*1.1,A,step(.32,tx+by*.12)),mix(A,C,.6),step(.58,tx+by*.1));c=m*(.1+.82*q4)+B*.05;
c*=1.-.45*step(abs(R2*.0+(rg.y/rr+.95)*1.),.22);}
if(ri>.5&&fr>.5)c=rc;
vec2 M=vec2(cos(T*.06)*.62-.2,.24+sin(T*.06)*.1)*H,ml=q-M;float mr=.055*H;if(length(ml)<mr&&!(r<rr)){float li=dot(ml/mr,vec2(-.62,.6));c=mix(B,C,.55)*(.25+.6*step(-.2,li+by*.5-.2))*(1.-.2*step(.6,n(ml*.6+2.)));}
c*=1.-.3*dot(p,p);"# },
Fx { id: "palco", name: "Fari sul palco", over: false, cat: "Musica", src: r#"
float hz=f(vec2(p.x*1.5-T*.045,p.y*2.1+T*.02)),h2=n(vec2(p.x*3.2+T*.07,p.y*4.+3.-T*.03));
float fog=.35+1.1*hz*(.6+.6*h2),fl=-.3;
c=mix(B*.09,B*.34+A*.05,smoothstep(.55,-.3,p.y))*(.5+.8*hz);
vec3 gr=vec3(0);
for(int i=0;i<3;i++){float k=float(i),s=k-1.;vec2 q=p-vec2(s*.62,fl+.015);float an=sin(T*(.11+.013*k)+k*2.3)*.5-s*.12;vec2 dr=vec2(sin(an),cos(an));float al=dot(q,dr),sd=dot(q,vec2(dr.y,-dr.x));float w=.006+max(al,0.)*.07;gr+=mix(B,A,.35)*exp(-sd*sd/(w*w))*smoothstep(0.,.03,al)*.10/(.12+max(al,0.));}
c+=gr*fog*step(fl,p.y);
for(int i=0;i<7;i++){float k=float(i),s=k-3.;vec2 ps=vec2(s*.265,.55-.006*s*s),q=p-ps;
float an=sin(T*(.15+.017*k)+k*1.9)*.36-s*.05;vec2 dr=vec2(sin(an),-cos(an));
float al=dot(q,dr),sd=dot(q,vec2(dr.y,-dr.x)),fy=fl-.045-.035*mod(k*2.,3.),tf=(ps.y-fy)/-dr.y;
vec3 col=mix(mix(A,C,.5+.5*sin(k*2.1+T*.05)),B*1.6,.35*mod(k,2.));
float w=.011+max(al,0.)*(.085+.05*D);
float b=(exp(-sd*sd/(w*w))*.55+exp(-sd*sd/(w*w*.12))*.35)*smoothstep(0.,.04,al)*smoothstep(tf+.03,tf-.05,al)*.3/(.22+max(al,0.));
c+=col*b*fog*(.75+.5*D);
vec2 e=vec2(p.x-ps.x-dr.x*tf,p.y-fy);
c+=col*(exp(-dot(e*vec2(7.,26.),e*vec2(7.,26.)))*.55+exp(-abs(e.x)*13.)*exp(-abs(e.y)*9.)*.1)*smoothstep(fl+.012,fl-.03,p.y)*(.7+.5*hz);
c+=mix(col,C,.5)*(.00022/(dot(q,q)+.0005)*.9+exp(-length(q)*16.)*.22);}
float gl=smoothstep(fl+.006,fl-.006,p.y);
c+=mix(A,C,.3)*exp(-abs(p.y-fl)*34.)*.10*(.5+hz);
c*=1.-gl*.25;
c*=1.-.35*dot(p*vec2(.6,.9),p*vec2(.6,.9));
c=c/(1.+c*.35);c+=(h(g)-.5)/200.;
"# },
Fx { id: "onda3d", name: "Onda sonora 3D", over: false, cat: "Musica", src: r#"
float e=1./R.y,hor=.2;
c=mix(B*.24,B*.05,smoothstep(.05,.5,p.y));
c+=mix(A,C,.25)*exp(-abs(p.y-hor)*11.)*exp(-p.x*p.x*2.2)*.36+A*.11*exp(-length((p-vec2(0,hor))*vec2(1.,1.6))*3.);
c+=C*star(p+T*.002,34.,.1)*.18*smoothstep(.15,.4,p.y);
float am=.22+.36*D,tk=1.;vec3 ac=vec3(0);
for(int i=0;i<22;i++){
float k=float(i),z=1.+k*.165+k*k*.0095,x=p.x*(.75+z*.95);
float ev=exp(-p.x*p.x*(1.1+z*.45)),top=hor-(.66-1.5*ev*am)/z;
if(p.y>top+.05)continue;
float w1=x*2.1+k*.22-T*.40,w2=x*5.3-k*.38+T*.52,w3=x*.9-k*.15-T*.3;
float s1=sin(w1),s2=sin(w2),s3=sin(w3);
float v=.52+.42*s1*s3+.27*s2,ht=v*v*ev*am;
float sl=2.*v*(.9*cos(w1)*s3+1.43*cos(w2))*(.75/z+.95)*ev*am;
float y=hor-(.66-ht)/z,d=(p.y-y)/sqrt(1.+sl*sl);
float fd=exp(-(z-1.)*.24),w=.0009+.0014/z;
vec3 col=mix(mix(B*1.4,A*1.05,smoothstep(.01,.2,ht)),C,smoothstep(.16,.5,ht)*.9);
float li=smoothstep(w+e,w-e*.6,abs(d))*min(1.,w/e*.9)*(.3+.7*fd);
ac+=tk*(col*1.15*li+col*exp(-abs(d)*(60.+z*14.))*.15*fd);tk*=1.-li;
float bd=smoothstep(e,-e,d);
ac+=tk*bd*(mix(B*.09,A*.06,.5)*fd+col*exp(min(d,0.)*20.)*.17*fd+mix(A,C,.25)*(1.-fd)*.10*exp(-p.x*p.x*2.));
tk*=1.-bd;if(tk<.02)break;}
c=ac+tk*c;
c*=1.-.45*smoothstep(.5,1.05,abs(p.x));
c+=(h(g)-.5)/220.;
"# },
Fx { id: "anelloeq", name: "Anello EQ", over: false, cat: "Musica", src: r#"
float e=1./R.y,r=length(p)+1e-4,a=atan(p.x,-p.y)/6.28318,N=96.,r0=.25;
float hz=n(p*2.2+vec2(T*.05,-T*.03));
c=mix(B*.34,B*.05,smoothstep(.0,.95,r))*(.55+.7*hz);
float id=floor(a*N)+.5,q=abs(id)/N*2.,ac=abs(a)*2.;
float v=n(vec2(q*7.,T*.5))*.62+n(vec2(q*19.+9.,T*.8))*.38;v*=v*1.9;
float vs=n(vec2(ac*7.,T*.5))*.62+n(vec2(ac*19.+9.,T*.8))*.38;vs*=vs*1.9;
float gg=(.09+.15*D),ln=.008+v*gg,ls=.008+vs*gg;
vec3 ca=mix(mix(A,C,smoothstep(.15,.9,.5+.5*sin(ac*5.+T*.15))),mix(B,A,.3)*1.5,smoothstep(.45,1.,.5+.5*sin(ac*3.-T*.11+2.))*.7);
float lx=(fract(a*N)-.5)/N*6.28318*r,w=.0042;
float d1=length(vec2(lx,r-r0-clamp(r-r0,0.,ln)))-w;
float li=ln*.42,ri=r0-.016,d2=length(vec2(lx,ri-r-clamp(ri-r,0.,li)))-w*.75;
float tp=clamp((r-r0)/gg,0.,1.);
c+=ca*exp(-max(r-r0-ls*.6,0.)*15.)*exp(-max(r0-r,0.)*26.)*.42;
c+=ca*.10*exp(-abs(r-r0)*6.);
c=mix(c,mix(ca*.75,mix(ca,C,.75)*1.15,tp),smoothstep(e,-e,d1));
c=mix(c,ca*.42,smoothstep(e,-e,d2)*.8);
c+=mix(ca,C,.5)*(smoothstep(.0016+e,.0006,abs(r-r0+.008))*.7+exp(-abs(r-r0+.008)*120.)*.25);
for(int i=0;i<3;i++){float k=float(i),t=fract(T*.07+k/3.),rr=r0+.06+t*.75;float wv=(vs-.35)*.05*(1.-t);
c+=mix(A,C,k*.35)*exp(-pow(abs(r-rr-wv)/(.0025+.012*t),1.3))*.20*smoothstep(0.,.25,t)*(1.-t);}
float fl=exp(-pow(abs(p.x)*1.6,2.))*exp(-pow((p.y+.53)*7.,2.));c+=A*fl*.14;
c*=1.-.30*smoothstep(.55,1.05,r);
c+=(h(g)-.5)/200.;
"# },
Fx { id: "marebarre", name: "Mare di barre", over: false, cat: "Musica", src: r#"
float e=1./R.y,hor=.13,H=.62,sx=p.x<0.?-1.:1.,ax=abs(p.x)+1e-4,dn=4.6;
vec3 sky=mix(B*.26,B*.05,smoothstep(hor,.55,p.y))*(.7+.6*n(p*2.+T*.04))+mix(A,C,.3)*exp(-abs(p.y-hor)*9.)*exp(-p.x*p.x*1.3)*.42+A*.14*exp(-length((p-vec2(0,hor))*vec2(.8,1.3))*3.2);
vec3 far=mix(B*.26,A*.40,.5)*(.45+.55*exp(-p.x*p.x*1.3));
float tr=T*.14,fr=fract(tr),rb=mod(floor(tr),628.),tk=1.,am=.28+.62*D;vec3 ac=vec3(0);
#define marebarreH(cc) (sk*(.025+am*pow(.5+.27*sin((cc)*sx*.47+rw*.53-T*.33)+.23*sin((cc)*sx*1.31-rw*.9+T*.47),2.6)))
for(int i=0;i<16;i++){
float k=float(i),z=.80+(k-fr)*.345,z2=z+.215,rw=rb+k,px=e*z*1.1,sk=smoothstep(.62,1.25,z);
float wy=H-(hor-p.y)*z,mx=sk*(.025+am);if(H-(hor-p.y)*(p.y<hor?z2:z)>mx+.02&&wy>mx+.02)continue;
float fg=exp(-max(z-1.,0.)*.36),X=ax*z*dn+.5,cc=floor(X),hh=marebarreH(cc),lx=abs(X-cc-.5);
float al=smoothstep(.34+px*dn,.34-px*dn,lx)*smoothstep(hh+px,hh-px,wy);vec3 col,tp;
if(al>.001){float q=clamp(wy/am,0.,1.);tp=mix(A,C,smoothstep(.12,.55,hh));
col=mix(B*.10,mix(B*1.1,A,smoothstep(.0,.55,q)),.10+.8*q)+tp*exp(-(hh-wy)*20.)*.55;
col*=.8+.2*smoothstep(.34,.1,lx);col=mix(far,col,fg);ac+=tk*al*col;tk*=1.-al;}
float X2=ax*z2*dn+.5,cs=floor(X2-.16),xe=cs-.34;
if(cs>=1.){float zs=xe/(ax*dn);if(zs>z&&zs<z2){float hs=marebarreH(cs),ys=H-(hor-p.y)*zs;
al=smoothstep(hs+px,hs-px,ys)*smoothstep(-px,px,ys);float q=clamp(ys/am,0.,1.);
col=mix(far,mix(B*.05,mix(B,A,q)*.6,.1+.8*q)+mix(A,C,smoothstep(.12,.55,hs))*exp(-(hs-ys)*24.)*.2,fg);ac+=tk*al*col;tk*=1.-al;}}
if(p.y<hor){float ct=floor(ax*(z+.107)*dn+.5),ht=marebarreH(ct),zt=(H-ht)/(hor-p.y);
if(ht<H&&zt>z-px&&zt<z2+px){al=smoothstep(.34+px*dn,.34-px*dn,abs(ax*zt*dn-ct))*smoothstep(z-px*2.,z,zt)*smoothstep(z2+px*2.,z2,zt);
tp=mix(A,C,smoothstep(.12,.55,ht));col=mix(far,tp*(.30+.55*smoothstep(.03,.4,ht)),fg);ac+=tk*al*col;tk*=1.-al;}}
if(tk<.02)break;}
#undef marebarreH
vec3 gd=p.y<hor?mix(B*.06,far,smoothstep(-.2,hor,p.y)):sky;
c=ac+tk*gd;
c+=mix(A,C,.35)*exp(-abs(p.y-hor)*13.)*exp(-p.x*p.x*1.6)*.12;
c*=1.-.35*smoothstep(.45,1.05,abs(p.x));c=c/(1.+c*.2);c+=(h(g)-.5)/220.;
"# },
Fx { id: "vinile", name: "Solchi di vinile", over: false, cat: "Musica", src: r#"
float e=1./R.y,w=.95/(1.14-p.y*.92);
vec2 q=vec2(p.x*w*1.12,w)-vec2(.5,.66);
float r=length(q),a=atan(q.y,q.x);vec2 d=q/(r+1e-4),dr=r2(T*.55)*d;
float fw=w*w*.97*e*1.3;
float ge=n(vec2(r*64.,dr.x*1.5)),gf=n(vec2(r*190.,dr.y*2.+5.));
float s1=sin(r*520.),s2=sin(r*1290.+1.);
float gv=s1*.5*smoothstep(.55,.12,fw*83.)+s2*.3*smoothstep(.55,.12,fw*205.);
float tx=r*7.3+.4,sep=smoothstep(.035+fw*4.,.01,abs(fract(tx)-.5))*step(.34,r);
float in1=smoothstep(.27-fw,.27+fw,r),ou=smoothstep(1.28+fw,1.28-fw,r);
float wb=(ge-.5)*.16+(gf-.5)*.10+gv*.05;
float L1=a-T*.11+wb,L2=a-T*.11-1.25+wb*1.3,L3=a+T*.07+.6+wb;
float sh=.5+.9*D;
float k1=pow(abs(cos(L1)),26.),k2=pow(abs(cos(L2)),60.),k3=pow(abs(cos(L3)),9.);
float gl=.62+.38*gv+.35*(ge-.5);
vec3 v=mix(B*.055,vec3(.012),.4)*(1.+gv*.5);
v+=(A*k1*.62+mix(C,vec3(1),.15)*k2*.62+mix(B,A,.25)*k3*.34)*gl*sh*(1.-sep*.75);
v+=pal(r*.9+a*.16+.1)*k1*.12*sh;
v+=C*sep*(k1+k2)*.10;
v*=.55+.5*smoothstep(1.3,.3,r);
v+=C*smoothstep(.016+fw*2.,.0,abs(r-1.262))*(.05+.5*(k1+k2)*sh);
float lb=smoothstep(.235+fw,.235-fw,r);
vec3 la=mix(A*.62,mix(A,C,.35)*.8,.5+.5*sin(a*1.-T*.11))*(.7+.3*smoothstep(.0,.2,r));
la*=1.-.35*smoothstep(fw+.003,.001,abs(r-.19))-.25*smoothstep(fw+.003,.001,abs(r-.085));
la=mix(la,vec3(.01),smoothstep(.018+fw,.018-fw,r));
vec3 bg=mix(B*.20,B*.05,smoothstep(.0,.5,p.y))+A*.12*exp(-length(p-vec2(-.75,.45))*3.2);
bg*=.35+.65*smoothstep(1.28,1.62,r);
v=mix(mix(B*.05,vec3(.01),.5)+(k1+k2*.5)*A*.05,v,in1);
c=mix(bg,mix(v,la,lb),ou);
c*=.62+.38*smoothstep(-.55,-.1,p.y)*smoothstep(1.1,.5,length(p*vec2(.8,1.)));
c=c/(1.+c*.3)*1.15;c+=(h(g)-.5)/200.;
"# },
Fx { id: "laserclub", name: "Laser morbidi", over: false, cat: "Musica", src: r#"
float s1=f(p*1.9+vec2(T*.06,-T*.03)),s2=n(p*4.3+vec2(-T*.10,T*.05)+s1*2.4);
float fog=.10+1.9*s1*s1*(.4+1.*s2);
c=mix(B*.10,B*.38,smoothstep(.5,-.5,p.y))*(.25+1.4*s1*s1*1.6);
for(int i=0;i<4;i++){float k=float(i);
vec2 s=i==0?vec2(-.99,-.40):i==1?vec2(.99,-.40):i==2?vec2(-.38,.62):vec2(.38,.62);
float ba=i==0?.95:i==1?-.95:i==2?2.85:-2.85;
vec2 q=p-s;float r=length(q),a=atan(q.x,q.y)-ba-sin(T*(.13+.02*k)+k*1.7)*.22;
a=a>3.14159?a-6.28318:a<-3.14159?a+6.28318:a;
float nb=i>1?1.:2.,sp=(.11+.09*D)*(1.+.5*sin(T*(.17+.015*k)+k*2.4));
float j=clamp(floor(a/sp+.5),-nb,nb),da=a-j*sp,ds=abs(sin(clamp(da,-1.57,1.57)))*r+max(abs(da)-1.57,0.);
vec3 col=i<2?mix(A,C,.12*abs(j)):mix(B*1.6,C,.30+.2*abs(j));
float w=.0022+.0042*r,att=exp(-r*.75)*smoothstep(0.,.05,r);
float co=exp(-ds*ds/(w*w)),hl=exp(-ds*ds/(w*w*14.)),gw=exp(-ds*(15.-4.*r));
c+=(mix(col,C,.55)*co*.62*(.45+.6*fog)+col*hl*.42*(.2+fog)+col*gw*.26*fog)*att;
c+=col*smoothstep((nb+.3)*sp,nb*sp*.4,abs(a))*fog*att*.17;
c+=mix(col,C,.5)*exp(-r*11.)*.4;}
c*=1.-.3*smoothstep(.4,1.,length(p));
c=c/(1.+c*.45);c+=(h(g)-.5)/190.;
"# },
Fx { id: "sferaspecchi", name: "Sfera a specchi", over: false, cat: "Musica", src: r#"
float e=1./R.y,RB=.155;vec2 bc=vec2(0,.245),q=p-bc;float r=length(q);
float hz=f(p*1.5+vec2(T*.03,1.));
c=mix(B*.40,B*.07,smoothstep(.05,1.05,r))*(.55+.75*hz)+A*.10*exp(-r*3.2);
for(int i=0;i<3;i++){float k=float(i);
vec3 v=normalize(vec3(q,.62-.13*k));float lo=atan(v.x,v.z)+T*(.075+.012*k)+k*2.,la=asin(v.y);
float N=6.5+k*2.7,ry=la*N+k*.37,iy=floor(ry),cl=cos((iy+.5)/N);
float rx=lo*N*cl+h(iy+k*9.)*5.;vec2 id=vec2(mod(floor(rx),173.),iy+k*31.),l=vec2(fract(rx),fract(ry))-.5;
float w=h(id+2.3),w2=fract(w*57.31);l+=(vec2(w2,fract(w*113.7))-.5)*.36;l=r2((w-.5)*.9)*l;
float sz=.115+.10*w2,bl=.05+.05*k;vec2 m=abs(l)*vec2(1.,1.15);float d=pow(pow(m.x,3.)+pow(m.y,3.),.3333);
float on=step(.30-.22*D,w)*(.45+.55*sin(T*.45+w*40.)*.5+.3*w2);
vec3 col=w2<.45?A:w2<.72?mix(C,vec3(1),.2):mix(B,A,.25)*1.5;
c+=col*on*(smoothstep(sz+bl,sz-bl,d)*.50+exp(-d*d*26.)*.12)*(1.-.22*k)*smoothstep(1.35,.25,r)*smoothstep(RB,RB+.12,r);}
float an=atan(q.x,-q.y),ry=n(vec2(cos(an+T*.05)*7.,sin(an+T*.05)*7.+T*.04));
c+=mix(A,C,.4)*pow(ry,3.)*exp(-r*3.)*.42*smoothstep(RB*.9,RB*1.3,r);
c+=C*exp(-max(r-RB,0.)*17.)*.13;
c*=1.-.8*smoothstep(.0016+e,.0006,abs(p.x))*step(bc.y,p.y);
if(r<RB+e*2.){vec2 m=q/RB;float rr=min(dot(m,m),.999),nz=sqrt(1.-rr);
float N=7.2,la=asin(clamp(m.y,-.999,.999)),yy=la*N,iy=floor(yy),cy=(iy+.5)/N,cl=cos(cy);
float M=max(floor(6.28318*N*cl+.5),5.),lo=atan(m.x,nz)+mod(T*.16,6.28318),xx=lo/6.28318*M,ix=floor(xx);
float lc=(ix+.5)/M*6.28318-mod(T*.16,6.28318);vec3 nn=vec3(sin(lc)*cl,sin(cy),cos(lc)*cl);
vec2 tl=abs(vec2(fract(xx),fract(yy))-.5);float pxl=e/RB*N/max(nz,.25);
float ed=smoothstep(.49,.43-pxl*.5,tl.x)*smoothstep(.49,.43-pxl*.5,tl.y);
float ti=h(vec2(mod(ix,M),iy+3.));nn=normalize(nn+(ti-.5)*.16);
vec3 rf=reflect(vec3(0,0,-1),nn);
float en=n(rf.xy*3.2+vec2(5.,T*.12))*n(rf.yx*2.1+9.);
vec3 b=mix(B*.28,A*.75,smoothstep(.12,.55,en))+C*smoothstep(.34,.72,en)*.65;
b+=mix(C,vec3(1),.5)*pow(max(dot(nn,normalize(vec3(-.45,.6,.65))),0.),22.)*1.1+A*pow(max(dot(nn,normalize(vec3(.7,-.1,.6))),0.),14.)*.7;
b*=(.55+.6*ti)*(.30+.70*nz);b=mix(B*.05,b,ed*.93+.07);
c=mix(c,b,smoothstep(RB+e,RB-e,r));}
c=c/(1.+c*.3);c+=(h(g)-.5)/200.;
"# },
Fx { id: "altoparlante", name: "Altoparlante", over: false, cat: "Musica", src: r#"
float e=1.2/R.y,r=length(p)+1e-4,a=atan(p.y,p.x);vec2 d=p/r;
float bt=pow(.5+.5*sin(T*2.1),3.),mv=(.25+.75*D)*bt;
float hz=f(p*1.7+vec2(-T*.04,T*.02));
c=mix(B*.20,B*.04,smoothstep(.3,1.05,r))*(.6+.7*hz);
float dd=r+(n(d*1.6+T*.1)-.5)*.045*smoothstep(.36,.8,r);
for(int i=0;i<5;i++){float k=float(i),t=fract(T*.0955*1.75*.5+k*.2),rr=.34+t*.85,w=.007+.045*t;
float x=(dd-rr)/w;c+=mix(A,C,.5+.5*sin(k*2.3))*(exp(-x*x)*.42+exp(-abs(dd-rr)*13.)*.10)*(1.-t)*(1.-t)*smoothstep(0.,.1,t)*(.45+.9*D)*smoothstep(.37,.43,r);}
c+=A*.16*exp(-max(r-.37,0.)*9.);
float rc=r/(1.+.022*mv);
vec3 L=normalize(vec3(-.5,.65,.62));
float dh=0.,ds;vec3 al=vec3(.02);float sp=0.,sh=20.;
if(r<.41){
if(r>.352){float x=(r-.381)/.029;dh=-pow(abs(x),5.)*sign(x)*1.6;al=mix(B*.22,vec3(.06),.45);sp=.55;sh=18.;
float br=n(vec2(r*420.,1.))*.5+n(d*9.)*.3;al*=.75+.5*br;
float s8=6.28318/8.,aa=mod(a+s8*.5,s8)-s8*.5;vec2 sc=vec2(cos(aa),sin(aa))*r-vec2(.381,0.);float sr=length(sc);
al*=mix(1.,.25,smoothstep(.0125+e,.0125-e,sr));al+=C*.20*smoothstep(.0095+e,.0095-e,sr)*(.6+.4*sin(atan(sc.y,sc.x)+1.+a));al*=mix(1.,.2,smoothstep(.0018+e,.0018-e,abs(sc.y+sc.x*.4))*step(sr,.0075));}
else if(rc>.285){float x=clamp((rc-.3185)/.0335,-.98,.98);dh=-x/sqrt(1.-x*x)*.9*(1.-.25*mv);al=mix(B*.10,vec3(.028),.5);sp=.65;sh=11.;}
else if(rc>.108){dh=.62-.12*mv;al=mix(B*.30,A*.13,smoothstep(.28,.10,rc));
al*=.86+.10*sin(rc*330.)*smoothstep(.6,.2,e*52.)+.16*(n(vec2(rc*38.,1.)+d*13.)-.5);sp=.16;sh=5.;al*=.35+.65*smoothstep(.105,.2,rc);}
else{float x=rc/.108;dh=-x*.95;al=mix(A*.42,B*.5,.35+.3*x);sp=.95;sh=26.;}
vec3 N=normalize(vec3(-dh*d,1.));float df=max(dot(N,L),0.);vec3 H=normalize(L+vec3(0,0,1));float ss=pow(max(dot(N,H),0.),sh);
vec3 L2=normalize(vec3(.75,-.45,.4));float d2=max(dot(N,L2),0.),s2=pow(max(dot(N,normalize(L2+vec3(0,0,1))),0.),sh);
vec3 s=al*(.20+1.5*df)+mix(C,vec3(1),.2)*ss*sp*.42+A*(d2*.10+s2*sp*.5);
float rg=abs(cos(a-2.25-.15*sin(T*.2)));if(r>.352)s+=C*pow(rg,14.)*.16;else if(rc<.285&&rc>.108)s+=mix(A,C,.35)*pow(rg,10.)*.13*smoothstep(.108,.2,rc);
s*=1.-.75*smoothstep(.008,.0,abs(r-.352))-.7*smoothstep(.008,.0,abs(rc-.285))-.75*smoothstep(.007,.0,abs(rc-.108));
s+=A*mv*.10*exp(-rc*6.);
c=mix(s,c,smoothstep(.41-e,.41+e,r));}
c*=1.-.28*smoothstep(.45,1.05,r);c=c/(1.+c*.25);c+=(h(g)-.5)/220.;
"# },
Fx { id: "folla", name: "Folla al live", over: false, cat: "Musica", src: r#"
float e=1.2/R.y,hz=n(vec2(p.x*1.9+T*.04,p.y*2.7-T*.03))*.62+n(vec2(p.x*4.6-T*.05,p.y*6.+3.))*.34,tk=1.;vec3 ac=vec3(0);
for(int i=0;i<4;i++){float k=3.-float(i),s=i==3?.085:i==2?.125:i==1?.19:.30,by=i==3?-.145:i==2?-.215:i==1?-.315:-.475;
ac+=tk*mix(A,B,.35)*exp(-pow((p.y-by+.02)*9.,2.))*.05*(1.2-.3*k)*hz;
float X=p.x/s+k*3.7+.5*sin(T*.05+k),Y=(p.y-by)/s,ic=floor(X),dm=9.;if(Y>1.3)continue;
for(int j=-1;j<=1;j++){float id=ic+float(j),w=h(id*1.7+k*11.+40.),w2=fract(w*57.31);
float bo=.055*sin(T*(1.5+.35*w)+w*6.28)*(.4+D),x=X-id-.5-(w-.5)*.34,y=Y-bo-(w2-.5)*.34;if(abs(x)>.95)continue;
float sz=.88+.2*w2,hx=x-.02*sin(T+w*9.);
float hd=(length(vec2(hx,(y-.01)*(y>0.?.90:.76))/sz)-.178);
hd=min(hd,(length(vec2(abs(hx)-.172*sz,(y+.015)*.7))-.030));
if(w2>.35&&w2<.62)hd=min(hd,length(vec2(hx*.85,y-.06+.35*hx*hx))-.205*sz);
float nk=max(abs(x)-.078-.25*max(-y-.22,0.),max(y,-y-.5)),sl=abs(x);
float bd=length(vec2(sl*.86,min(y+.86+.10*sl*sl,0.)*0.+max(y+.80,0.)*1.12))-.40;
float dd=min(hd,min(nk,bd));
if(w2>.66-.42*D&&dd*s>-e){for(int m=0;m<2;m++){float sg=m==0?-1.:1.;if(m==1&&w<.5)break;if(w>.3&&w<.5)sg=1.;
float sw=sin(T*(1.05+.2*w)+w*5.+float(m)*.5)*.09;vec2 z=vec2(x,y),a0=vec2(sg*.34,-.58),a1=vec2(sg*(.47+.08*w2)+sw*.35,-.02+.12*w),a2=vec2(sg*(.36+.14*w)+sw,.50+.28*w);
vec2 u1=a1-a0,v1=z-a0;float t1=clamp(dot(v1,u1)/dot(u1,u1),0.,1.);float q1=length(v1-u1*t1)-mix(.100,.068,t1);
u1=a2-a1;v1=z-a1;t1=clamp(dot(v1,u1)/dot(u1,u1),0.,1.);float q2=length(v1-u1*t1)-mix(.066,.040,t1);
vec2 hv=r2(sg*.15-sw*2.)*(z-a2)-vec2(0,.10);float q3=(length(hv*vec2(1.5,.85))-.082)*.75;
hv=r2(sg*.55)*(hv-vec2(-sg*.055,-.02));float q4=(length(hv*vec2(2.1,.9))-.058)*.6;
dd=min(dd,min(min(q1,q2),min(q3,q4)));}}
dm=min(dm,dd);}
float al=smoothstep(e,-e,dm*s);if(al<.002)continue;
vec3 col=mix(mix(A,B,.55)*.32,B*.03,smoothstep(0.,2.6,k))*(.7+.5*hz);
col+=mix(A,C,.5)*smoothstep(-.0075,0.,dm*s)*exp(-p.x*p.x*1.6)*(.52-.09*k)*smoothstep(-.55,.25,Y)*(.12+.88*smoothstep(-.36,-.10,p.y));
col+=mix(A,B,.4)*smoothstep(-.10,0.,dm)*.045*smoothstep(-.9,.3,Y);
ac+=tk*al*col;tk*=1.-al;if(tk<.02)break;}
if(tk>=.02){
c=mix(B*.50,B*.10,smoothstep(-.15,.55,p.y))*(.45+.9*hz);
c+=mix(A,C,.25)*exp(-length((p-vec2(0,-.06))*vec2(.95,1.7))*3.3)*.75*(.6+.6*hz);
for(int i=0;i<6;i++){float k=float(i),s=k-2.5;vec2 q=p-vec2(s*.30,-.12);float an=s*.17+sin(T*(.16+.02*k)+k*1.8)*.26;
vec2 dr=vec2(sin(an),cos(an));float al=dot(q,dr),sd=dot(q,vec2(dr.y,-dr.x)),w=.012+max(al,0.)*.10;
c+=mix(mix(A,C,.3),mix(B,C,.35)*1.3,mod(k,2.))*exp(-sd*sd/(w*w))*smoothstep(-.01,.08,al)*.17/(.2+max(al,0.))*(.3+1.1*hz);
c+=C*(.00026/(dot(q,q)+.0007));}}
c=ac+tk*c;
c=c/(1.+c*.3);c*=1.-.25*smoothstep(.5,1.05,length(p));c+=(h(g)-.5)/200.;
"# },
Fx { id: "nastrofreq", name: "Nastro di luce", over: false, cat: "Musica", src: r#"
float e=1./R.y,hz=f(p*1.3+vec2(T*.03,-T*.02)),x=p.x;
c=mix(B*.06,B*.34,smoothstep(.6,.0,abs(p.y+.02)))*(.4+hz);
for(int i=0;i<4;i++){float k=float(i),t=T*(.20+.025*k)+k*1.55,ev=exp(-x*x*.9);
float cy=.02+(k-1.5)*.028+sin(x*1.6+t)*.10+sin(x*2.9-t*.8+k)*.055*ev;
float tw=x*2.15-t*.9+k*.9,bw=(.05+.17*D)*(1.-.10*k)*(.45+.55*ev);
float rp=(sin(x*17.-T*.9+k*2.)*.5+sin(x*27.+T*.7+k)*.3)*.011*ev*(.5+.5*sin(x*3.-T*.4+k));
float ya=cy+sin(tw)*bw+rp,yb=cy+sin(tw+1.15)*bw*.8-rp*.7;
float wd=yb-ya,aw=abs(wd),lo=min(ya,yb),hi=max(ya,yb);
float s=(p.y-ya)/(wd+(wd<0.?-.0015:.0015)),sc=clamp(s,0.,1.);
float ins=smoothstep(lo-e*1.5,lo+e*1.5,p.y)*smoothstep(hi+e*1.5,hi-e*1.5,p.y);
float N=15.,lw=aw/N,ln=pow(.5+.5*cos(sc*N*6.28318),4.);ln=mix(.27,ln,smoothstep(1.5,4.,lw/e));
vec3 ca=k<.5?A:k<1.5?mix(A,C,.55):k<2.5?B*1.6:mix(B,A,.6)*1.3;vec3 col=mix(ca,mix(ca,C,.65),mix(.5,sc,smoothstep(.0,.03,aw)));
float dn=min(.045/(aw+.02),1.3),fa=.35+.65*exp(-x*x*.7);
c+=col*ins*(.16+.75*ln)*dn*fa*(.55+.45*cos(tw+.6));
float da=abs(p.y-ya),db=abs(p.y-yb);
c+=mix(ca,C,.45)*(exp(-da*da/(e*e*2.5+2e-6))*.55+.0016/(da+.006))*fa+col*(exp(-db*db/(e*e*2.+1e-6))*.35+.0010/(db+.006))*fa;
float oz=max(max(p.y-hi,lo-p.y),0.);c+=col*exp(-oz*13.)*.085*fa*(.5+dn*.5);
float mr=-.40-(cy-.02)*.45;c+=col*exp(-pow((p.y-mr)/(.03+aw*.35),2.))*.075*fa;}
for(int i=0;i<1;i++){float k=float(i);vec2 q=p*(9.+k*5.)+vec2(T*(.10+.05*k),sin(T*.1+k)*.4);vec2 id=floor(q),l=fract(q)-.5;float w=h(vec2(mod(id.x,211.),id.y+k*17.));l+=(vec2(h(w*91.),h(w*57.))-.5)*.6;
c+=mix(A,C,w)*step(.7,w)*smoothstep(.05+.03*k,.0,length(l))*.4*exp(-abs(p.y)*3.5)*(.6+.4*sin(T*.8+w*80.));}
c*=1.-.35*smoothstep(.45,1.05,length(p));c=c/(1.+c*.45);c+=(h(g)-.5)/200.;
"# },
Fx { id: "grana", name: "Grana pellicola", over: true, cat: "Effetti", src: r#"
float s=max(1.,R.y/560.),F=T*9.,k0=mod(floor(F),89.),k1=mod(floor(F)+1.,89.),w=fract(F);w=w*w*(3.-2.*w);
vec2 q=r2(.4)*g/s;
float a0=n(q*.83+k0*vec2(17.3,9.1))*.6+n(q*1.9+k0*vec2(-5.7,23.3))*.4,a1=n(q*.83+k1*vec2(17.3,9.1))*.6+n(q*1.9+k1*vec2(-5.7,23.3))*.4;
float v=(mix(a0,a1,w)-.5)/sqrt(w*w+(1.-w)*(1.-w));
float vg=dot(p*vec2(.75,1.),p*vec2(.75,1.)),am=(.16+.50*D)*(.75+.6*smoothstep(.0,.6,vg));
vec3 li=mix(mix(C,A,.25),vec3(1),.45);
float hi=max(v,0.)*am,lo=max(-v,0.)*am*1.25+smoothstep(.16,.75,vg)*.34*(.4+D);
float dst=0.;
for(int i=0;i<4;i++){float k=float(i),t=T*.45+k*.27,id=mod(floor(t),97.),ft=fract(t);vec2 c0=vec2(h(vec2(id,k+2.))-.5,h(vec2(k+9.,id))-.5)*vec2(1.7,.95),d=p-c0;float an=h(vec2(id+5.,k))*6.28;d=r2(an)*d;
float ln=step(2.,k)*.022;d.y+=d.x*d.x*(h(an)-.5)*22.*step(2.,k);float dd=length(vec2(d.x-clamp(d.x,-ln,ln),d.y));
dst+=smoothstep(.0021+1./R.y,.0008,dd)*sin(ft*3.1416)*step(length(c0),9.)*smoothstep(.1,.35,length(c0));}
float sc=(n(vec2(p.x*260.,mod(floor(T*.3),50.)))-.78)*4.;sc=max(sc,0.)*smoothstep(.35,.8,abs(p.x))*sin(fract(T*.3)*3.1416)*(.6+.4*n(vec2(p.y*3.,T)));
hi+=dst*.20*(.5+D)+sc*.10*D;
o=vec4(li*hi,hi+lo*(1.-hi));
"# },
Fx { id: "bagliori", name: "Bagliori caldi", over: true, cat: "Effetti", src: r#"
vec3 wa=mix(vec3(1.,.40,.10),A,.36),ht=mix(vec3(1.,.74,.40),C,.38),ro=mix(vec3(1.,.16,.20),B*1.5,.40);vec3 ac=vec3(0);wa=max(mix(vec3(dot(wa,vec3(.34))),wa,1.45),0.);ht=max(mix(vec3(dot(ht,vec3(.34))),ht,1.5),0.);
float wr=n(p*1.6+vec2(T*.05,-T*.04)),w2=n(p*3.1+vec2(-T*.06,T*.05)+wr);
float y=p.y+.16*sin(T*.11);
float xr=.93-p.x+(wr-.5)*.34+y*y*.55+.10*sin(y*3.+T*.17),xl=.95+p.x+(w2-.5)*.26-.25*y+.9*max(y,0.)*max(y,0.);
float pr=.62+.38*sin(T*.19),pl=.55+.45*sin(T*.15+2.2);
float sz=.75+.5*D,r1=max(xr,0.)/sz,l1=max(xl,0.)/sz;
ac+=(ro*exp(-r1*r1*6.5)*.55+wa*exp(-r1*r1*22.)*.75+ht*exp(-r1*r1*95.)*.75)*pr;
ac+=(ro*exp(-l1*l1*8.)*.42+wa*exp(-l1*l1*30.)*.6+ht*exp(-l1*l1*130.)*.5)*pl;
vec2 q=r2(-.62+.06*sin(T*.07))*(p-vec2(.62+.12*sin(T*.09),.34));float st=exp(-pow(abs(q.x)*(4.2-1.*D)+(w2-.5)*.5,2.));
ac+=mix(wa,ro,.5+.5*sin(T*.13))*st*.34*smoothstep(-.35,.25,p.y+p.x*.25)*(.6+.4*sin(T*.21+1.));
float tp=.56-p.y+(wr-.5)*.2+.2*(p.x+.5)*(p.x+.5);ac+=wa*exp(-max(tp,0.)*max(tp,0.)*48.)*.35*(.6+.4*sin(T*.17+4.));
ac*=(.72+.5*w2)*(.42+.75*D);ac*=mix(.35,1.,smoothstep(.15,.7,length(p*vec2(.85,.9))));
ac=ac/(1.+ac*.45);ac+=(h(g)-.5)/200.*step(.01,ac.r);ac=max(ac,0.);
float al=max(ac.r,max(ac.g,ac.b));o=vec4(ac,al*.72);
"# },
Fx { id: "anamorfico", name: "Riflessi lente", over: true, cat: "Effetti", src: r#"
vec3 co=mix(vec3(.25,.55,1.),A,.55),wh=mix(C,vec3(1),.5),ac=vec3(0);float e=1./R.y;
for(int i=0;i<2;i++){float k=float(i);vec2 L=i==0?vec2(.50*sin(T*.075+.6),.30+.035*sin(T*.11)):vec2(-.58*sin(T*.06+1.7),-.355+.02*sin(T*.13));
float pw=(i==0?1.:.42)*(.9+.1*sin(T*.9+k*2.)),ds=.55+.75*D;vec2 d=p-L;float ax=abs(d.x),ay=abs(d.y);
float br=.72+.28*n(vec2(d.x*7.+k*5.,T*.2));
ac+=(mix(wh,co,smoothstep(0.,.35,ax))*exp(-ay*ay/(.0000085+e*e*.9))*exp(-ax*2.)*.85+co*exp(-ay*95.)*exp(-ax*1.7)*.42*br+co*exp(-ay*23.)*exp(-ax*2.6)*.16)*pw*ds;
ac+=co*(exp(-pow(abs(ay-.021),1.)*420.)*.10*exp(-ax*3.))*pw*ds;
float r=length(d*vec2(.8,1.));ac+=(wh*exp(-r*r*2600.)*1.1+mix(wh,co,.6)*exp(-r*17.)*.42+co*exp(-r*5.)*.12)*pw;
float an=atan(d.y,d.x);ac+=wh*pow(abs(cos(an*3.+.4)),60.)*exp(-r*20.)*.35*pw;
float rg=abs(length(d*vec2(.72,1.))-.215);ac+=mix(co,B*1.6,.5)*exp(-rg*rg*5200.)*.075*pw*(.5+.5*cos(an*2.))*ds;
if(i==0){for(int j=0;j<7;j++){float m=float(j),t=j<2?.45+m*.18:1.22+(m-2.)*.235;vec2 gp=L*(1.-t)+vec2(0.,.0),q=(p-gp)*vec2(1.75,1.);
float rr=.022+.062*h(m+3.)*(.6+.25*m),dd=length(q);float fi=smoothstep(rr+.006,rr-.010,dd),rm=exp(-pow((dd-rr*.92)/(.0045+.03*rr),2.));
vec3 gc=m<1.?co:m<3.?mix(B*1.7,A,.3):m<5.?A:mix(C,co,.5);float ce=mix(.35,1.,smoothstep(.08,.34,length(gp)));
ac+=gc*(fi*(.045+.07*dd/rr)+rm*.10*(.6+.4*q.x/rr))*ce*ds*(.65+.35*sin(T*.3+m*2.));}}
}
ac=max(ac,0.);ac=ac/(1.+ac*.25);o=vec4(ac,min(max(ac.r,max(ac.g,ac.b))*.55,1.));
"# },
Fx { id: "polvere", name: "Polvere in luce", over: true, cat: "Effetti", src: r#"
vec2 s=vec2(-1.02,.74),q=p-s;float ba=-.66+.03*sin(T*.07);vec2 dr=vec2(cos(ba),sin(ba));float al=dot(q,dr),sd=dot(q,vec2(-dr.y,dr.x));
float w=.055+al*.155,x=sd/w,wn=n(vec2(x*2.3+3.,T*.07))*.6+n(vec2(x*5.5+9.,T*.1))*.4;
float be=smoothstep(1.25,.25,abs(x))*smoothstep(-.1,.3,al)*exp(-max(al-.3,0.)*.62),sm=n(p*3.+vec2(-T*.05,T*.03))*.5+n(p*7.+vec2(T*.05,T*.04))*.25+.45;
vec3 li=mix(mix(C,A,.28),vec3(1),.25),ac=mix(li,A,.35)*be*(.35+.9*wn*wn*1.5)*sm*(.19+.19*D);
float pw=.10+be*1.25;
for(int i=0;i<6;i++){float k=float(i),sc=i<3?15.-k*3.:5.2-.9*(k-3.);vec2 z=r2(.5*k+.3)*p*sc+vec2(k*7.3,k*3.1);
z+=vec2(T*(.13+.02*k),-T*(.05+.015*k))+.45*vec2(sin(z.y*.7+T*.17+k),cos(z.x*.6-T*.15+k*2.));
vec2 id=floor(z),l=fract(z)-.5;id=mod(id,191.)+k*13.;float r=h(id),r1=fract(r*57.31),r3=fract(r*113.7);
l+=(vec2(r1,r3)-.5)*.62;l+=.06*vec2(sin(T*.5+r*30.),cos(T*.43+r1*30.));
float d=length(l),rd=i<3?.030+.045*r3:.05+.09*r1*r3,bl=i<3?.02+.03*k*.4:.035;
float m=smoothstep(rd+bl,rd-bl*.9,d)*(i<3?1.:.30+.45*smoothstep(rd*.2,rd,d));
float on=step((i<3?.50:.70)-.28*D,r);
ac+=mix(li,vec3(1),.3*r1)*m*on*pw*(i<3?.62:.24)*(.62+.38*sin(T*(.5+.5*r1)+r*50.));}
ac=ac/(1.+ac*.3);ac=max(ac+(h(g)-.5)/255.*be,0.);o=vec4(ac,max(ac.r,max(ac.g,ac.b))*.6);
"# },
Fx { id: "goccevetro", name: "Gocce sul vetro", over: true, cat: "Effetti", src: r#"
vec3 li=mix(C,vec3(1),.4),ac=vec3(0);float al=0.,e=1.5/R.y;
float mist=f(p*2.2+vec2(0,T*.01))*.085+.02;float wipe=0.;
#define vetroG(m,rr,px,st) {float q2=dot(m,m);float ma=smoothstep(1.+px/(rr),1.-px/(rr),sqrt(q2))*(st);if(ma>.003){float z=sqrt(max(1.-q2,0.));float lo=smoothstep(.55,-1.,m.y+.25*m.x)*(.35+.65*q2);float dk=smoothstep(-.35,.95,m.y-.1*m.x)*q2;vec2 hs=m-vec2(-.34,.42);float hi=exp(-dot(hs*vec2(1.,1.3),hs*vec2(1.,1.3))*19.);vec3 cc=mix(A,li,.35+.3*m.x)*lo*.62+li*hi*.95+mix(B,A,.4)*.10*z;float aa=clamp(.10+dk*.55+lo*.30+hi*.6,0.,1.);ac=mix(ac,cc,ma*aa)+cc*ma*(1.-aa)*.55;al=max(al*(1.-ma),0.)+ma*aa;}}
for(int i=0;i<3;i++){float k=float(i),sc=i==0?30.:i==1?17.:9.5;vec2 q=p*sc+vec2(k*5.3,k*9.1);q.x+=.5*mod(floor(q.y),2.);vec2 id=floor(q),l=fract(q)-.5;float r=h(id+k*31.),r1=h(id.yx+k*7.+3.),t=T*(.030+.02*r1)+r*7.;float ph=fract(t),r3=h(id+mod(floor(t),61.)*1.7+.3);
vec2 cn=(id+.5-vec2(k*5.3+.5*mod(id.y,2.),k*9.1))/sc;float on=step(.60-.38*D+k*.05+.30*smoothstep(.55,.08,length(cn*vec2(.7,1.))),r3),rr=(.13+.19*r1*r3)*smoothstep(0.,.07,ph)*(1.-.25*ph);l+=(vec2(r3,h(id+r3))-.5)*.36;l.x*=1.+.15*sin(r*40.);l.y*=.90;
vec2 m=l/max(rr,.01);if(on>.5&&dot(m,m)<1.6)vetroG(m,rr,e*sc,on*smoothstep(1.,.86,ph)*smoothstep(0.,.05,ph))}
for(int i=0;i<2;i++){float k=float(i),nc=i==0?5.6:8.5;float X=p.x*nc+k*.37+20.,ci=floor(X),r=h(ci*1.3+k*20.),sp=.055+.05*h(ci+k*9.+4.),t=T*sp+r*9.,id=mod(floor(t),83.),w=fract(t);
float r3=h(vec2(ci,id+k*5.));if(r3<.52-.45*D)continue;
float ez=w+.038*sin(w*18.85+r*6.)+.008*sin(w*43.98),yd=.66-1.45*(ez-.0);
float x0=(h(vec2(id,ci+3.))-.5)*.5,wy=x0+.10*sin(p.y*5.+r*20.)+.04*sin(p.y*13.+r3*9.),wd=x0+.10*sin(yd*5.+r*20.)+.04*sin(yd*13.+r3*9.);
float rr=(.017+.013*r3)*(i==0?1.15:.8),lx=(X-ci-.5-wy)/nc,dy=p.y-yd;
float tw=rr*.62,tl=.62*(.5+.5*r),tf=smoothstep(0.,rr,dy)*smoothstep(tl,0.,dy);
if(dy>0.&&dy<tl){float tx=lx/tw,ma=smoothstep(1.15,.75,abs(tx))*tf;wipe=max(wipe,ma);
vec3 cc=li*(smoothstep(.35,.8,-tx)*smoothstep(1.1,.8,-tx)*.26)+A*smoothstep(.3,.8,tx)*smoothstep(1.1,.8,tx)*.26;ac+=cc*ma;al+=ma*(.05+.12*smoothstep(.4,.9,abs(tx)));
float by=p.y*34.+r*9.,bi=floor(by),bf=fract(by)-.5,b1=h(vec2(bi,ci+id));vec2 m=vec2(lx+(b1-.5)*tw*.5,(bf+(b1-.5)*.3)/34.)/(rr*(.16+.34*b1)*(.35+.65*tf));if(b1>.35&&dot(m,m)<1.6)vetroG(m,rr*.4,e,smoothstep(.0,.25,tf))}
vec2 m=vec2((X-ci-.5-wd)/nc,dy);m.y*=m.y>0.?.62:1.05;m.x*=1.+.25*smoothstep(0.,rr*1.5,m.y);m/=rr;if(dot(m,m)<1.6)vetroG(m,rr,e,1.)}
#undef vetroG
al=clamp(al,0.,.92);float mi=mist*(.5+.9*D)*(1.-wipe)*(1.-al)*(.55+.9*smoothstep(.1,.7,length(p)));
ac+=mix(C,B,.45)*mi;al+=mi;o=vec4(max(ac,0.)*(.8+.2*D),min(al,1.));
"# },
Fx { id: "foglie", name: "Foglie d'autunno", over: true, cat: "Effetti", src: r#"
o=vec4(0);float ce=mix(.34,1.,smoothstep(.10,.48,length(p*vec2(.72,1.))));
for(int i=0;i<5;i++){float k=float(i),sc=i==4?1.5:5.6-k*.95,bl=(i==4?.036:.008+.010*abs(k-2.))+1.5*sc/R.y;
vec2 q=r2(.16)*p*sc;q.x-=T*(.10+.02*k)-k*3.7;float cx=floor(q.x),hc=h(mod(cx,173.)+k*19.);
q.y+=T*(.34+.20*hc)*(i==4?.8:1.)+hc*40.;float cy=floor(q.y);vec2 id=vec2(mod(cx,173.)+k*19.,mod(cy,179.)),l=vec2(q.x-cx,q.y-cy)-.5;
float r=h(id+.7),r1=h(id.yx+3.3),r3=h(id+r*9.);if(r<(i==4?.74:.86)-.55*D)continue;
float ph=r1*6.283,tt=T*(.55+.35*r);l-=vec2(.13*sin(tt+ph)+(r3-.5)*.16,.06*cos(tt*2.+ph)*.6+(r1-.5)*.2);
l=r2(ph*2.+.75*sin(tt+ph+.6)+T*.13*(r-.5))*l;
float rs=.21+.07*r3;if(dot(l,l)>rs*rs*2.3)continue;float fx=cos(tt*.9+ph*1.7),fy=.42+.58*abs(fx);l.y/=fy;l/=rs;
float d,ax=l.x,ay=abs(l.y),ve;
if(r3<.5||i==4){float u1=clamp((ax+1.)*.5,0.,1.),wi=.98*pow(u1,.62)*pow(1.-u1,.85)*1.12;wi*=1.+.07*cos(ax*26.);d=ay-wi;d=max(d*.75,abs(ax)-1.);
ve=smoothstep(.045,.0,ay)*.8+smoothstep(.10,.0,abs(fract((ax-ay*.75)*4.2)-.5))*.45;}
else{float a=atan(l.y,l.x-(-.25)),rr=length(l-vec2(-.25,0.)),aa=abs(a);float lb=.44+.62*pow(abs(cos(aa*2.5)),1.3)*(1.-.20*aa);lb*=1.+.10*cos(aa*18.);lb*=smoothstep(3.3,2.3,aa)*.45+.55;d=(rr-lb*.98)*.7;
float s1=abs(aa-1.2566*floor(aa/1.2566+.5));ve=smoothstep(.055,.0,s1*rr)*.8+smoothstep(.07,0.,abs(fract((rr-s1*.55)*4.5)-.5))*.35;}
float stm=max(abs(l.y-.06*sin(ax*3.))-.028,max(-1.38-ax,ax+.15));
float bb=bl/rs,m=max(smoothstep(bb,-bb,d),smoothstep(bb,-bb,stm)*.9);if(m<.003)continue;
vec3 w1=r<.55?vec3(.93,.50,.13):r1<.5?vec3(.78,.20,.09):vec3(.85,.66,.22);vec3 cc=mix(w1,r1<.5?mix(A,C,.45):mix(A,C,.75),.36)*1.06;cc=max(mix(vec3(dot(cc,vec3(.34))),cc,1.5),0.);
float lg=.55+.35*fx*.5+.30*(l.y*sign(fx)*.5+.5)+.12*ax;cc*=lg*(.82+.25*n(l*3.+r*50.));cc=mix(cc,mix(cc*1.4,C,.22),ve*.55*(i==4?.25:1.));cc*=mix(.72,1.,smoothstep(.0,-.3,d));
float a=m*(i==4?.52:.55+.1*k)*mix(ce,1.,i==4?-.2:0.);o=vec4(cc*a+o.rgb*(1.-a),a+o.a*(1.-a));}
"# },
Fx { id: "piume", name: "Piume", over: true, cat: "Effetti", src: r#"
o=vec4(0);float ce=mix(.38,1.,smoothstep(.10,.5,length(p*vec2(.72,1.))));
for(int i=0;i<12;i++){float k=float(i);if(k>4.+D*8.)break;float r=fract(k*.618+.13),r1=fract(k*.7549+.37),dz=fract(k*.382+.3),sz=.085+.10*dz*dz+.02*r;
float tt=T*(.020+.012*r)*(.8+.5*dz)+r1+k*.317,fy=fract(tt);if(abs(p.y-.72+1.44*fy)>sz*1.45+.022)continue;float id=mod(floor(tt),71.),r3=h(vec2(id,k));
float sw=T*(.42+.12*r)+r1*6.283;vec2 ps=vec2((r3-.5)*1.9+.11*sin(sw),.72-1.44*fy+.022*cos(sw*2.));
vec2 l=p-ps;if(dot(l,l)>sz*sz*2.1)continue;
float an=r3*6.283+.55*cos(sw)+.3*sin(sw*.37);l=r2(an)*l/sz;l.y+=(.26+.10*sin(sw*.8))*(l.x*l.x-.35);float tl=.62+.38*abs(cos(sw*.5+r*4.));l.y/=tl;
float x=clamp((l.x+1.)*.5,0.,1.),sd=l.y<0.?-1.:1.,ay=abs(l.y);
float wi=.36*pow(smoothstep(-.06,.62,x),1.15)*sqrt(max(1.-x*x*x*x,0.))*(sd>0.?1.:.72);
float br=(l.x-ay*1.15)*1.,nb=n(vec2(br*11.+r*40.,sd*3.+k))*.6+n(vec2(br*34.+r*9.,sd*5.+k))*.4;
float ew=wi*(.80+.34*nb);float cut=smoothstep(.80,.95,n(vec2(br*5.5+r*70.,sd*9.+2.)))*.75;
float bl=.030+.06*abs(dz-.55)+1.6/(R.y*sz),d=ay-ew;
float m=smoothstep(bl,-bl*1.6,d)*smoothstep(-1.,-.9,l.x)*(1.-cut*smoothstep(.10,.7,ay/max(wi,.02)));
float dn=smoothstep(.62,.0,length((l-vec2(-.66,0.))*vec2(1.35,2.4)))*(.25+.75*n(l*vec2(9.,13.)+r*20.))*.55;
float sh=smoothstep(.022+bl*.35,.004,ay)*smoothstep(-1.28,-1.2,l.x)*smoothstep(.95,.5,l.x);
float lin=.78+.22*sin(br*95.+nb*5.)*smoothstep(4.5,9.,R.y*sz/16.);
float al=clamp(m*(.50+.34*lin)+dn*.5+sh*.55,0.,1.);if(al<.003)continue;
vec3 cc=mix(mix(C,vec3(1),.42),mix(A,C,.35),smoothstep(.25,1.,x)*(.35+.5*r)+.1);cc*=.58+.34*sd*l.y/.36*.6+.36*x*lin+.18*tl;cc=mix(cc,mix(B,A,.5)*.9,.30*smoothstep(.5,0.,x)+.18*(1.-sd)*.5);cc+=C*sh*.22;
al*=(.50+.42*dz)*ce*smoothstep(0.,.06,fy)*smoothstep(1.,.94,fy);o=vec4(cc*al+o.rgb*(1.-al),al+o.a*(1.-al));}
"# },
Fx { id: "scintille", name: "Scintille", over: true, cat: "Effetti", src: r#"
vec3 ac=vec3(0),hot=mix(C,vec3(1),.5),wa=mix(mix(vec3(1.,.52,.15),A,.45),A,.2);float e=.9/R.y;
for(int i=0;i<22;i++){float k=float(i);if(k>6.+D*16.||p.y>.42)break;float sg=p.x<0.?-1.:1.;k+=sg>0.?37.:0.;float r=fract(k*.618+.21),tt=T*(.24+.15*r)+k*.3819,t=fract(tt);
float r1=h(vec2(mod(floor(tt),83.)+.5,k+1.)),r3=fract(r1*57.31),lf=(1.25+.55*r3)*t;
vec2 v=vec2(-sg*(.05+.62*r1*r1+.10*r3),.86+.66*r3);float dg=1./(1.+.62*lf);
vec2 ps=vec2(sg*.92,-.54)+v*lf*dg+vec2(.02*sg*lf*(r3-.5),-.36*lf*lf),q=p-ps;if(dot(q,q)>.0075)continue;
vec2 ve=v*dg*dg+vec2(0.,-.72*lf);float sp=length(ve)+1e-3,tl=(.030+.045*(1.-t))*sp*1.3;vec2 dr=ve/sp;
float al=dot(q,dr),sd=dot(q,vec2(-dr.y,dr.x)),u1=clamp(-al/tl,0.,1.),d=length(vec2(sd,al+u1*tl));
float w=(.0015+.0019*fract(r1*13.7))*(1.-.8*u1),fd=smoothstep(0.,.04,t)*(1.-t*t)*(.80+.20*sin(T*7.*(.5+r)+k*9.)),wn=smoothstep(.0075,.0015,dot(q,q));
ac+=(mix(hot,wa,smoothstep(.05,.8,t+u1*.4))*smoothstep(w+e,w*.2,d)*(1.-u1*.8)*1.2+wa*(.000022/(d*d+.00007))*(1.-u1*.65)*wn+wa*exp(-d*48.)*.15*wn)*fd;}
float s1=n(p*4.+vec2(0.,-T*.32)),s2=n(p*9.+vec2(s1*2.,-T*.5));
for(int i=0;i<2;i++){float sg=i==0?-1.:1.;vec2 q=(p-vec2(sg*.93,-.56))*vec2(1.,.8);float r=length(q);
ac+=wa*(exp(-r*7.5)*.75*(.9+.1*sin(T*1.7+sg))+exp(-r*2.9)*.20*(.3+.9*s1*(.5+s2)))*(.45+.75*D);}
ac=ac/(1.+ac*.22);ac=max(ac+(h(g)-.5)/255.*step(.01,ac.r),0.);o=vec4(ac,min(max(ac.r,max(ac.g,ac.b))*.5,1.));
"# },
Fx { id: "fumo", name: "Fumo che sale", over: true, cat: "Effetti", src: r#"
float y=u.y;vec2 q=vec2(p.x*1.55,p.y*.95-T*.085);
float w1=f(q*1.3+vec2(4.,0.))-.47,w2=n(q*2.9+vec2(w1*2.5,-T*.05))-.5;
vec2 z=q*1.7+vec2(w1*2.3+w2*.55,w1*1.1);
float a=n(z*1.3+2.),b=n(z*2.9+vec2(w2,5.)),b2=n(z*6.1+vec2(w1*3.,1.));
float rg=1.-abs(2.*a-1.);rg=pow(rg,2.6)*(.45+.75*b);float fi=pow(1.-abs(2.*b-1.),5.)*(.35+.65*b2)*.55;
float xb=p.x+w1*.55*y+w2*.07;
float pl=exp(-pow((xb+.60)/(.10+.25*y),2.))+exp(-pow((xb-.57)/(.11+.27*y),2.))*.95+exp(-pow((xb-.05)/(.09+.20*y),2.))*.40*smoothstep(.55,.0,y);
float ds=pl*(rg*1.05+fi)*smoothstep(1.08,.25,y)*smoothstep(-.12,.10,y);
ds+=smoothstep(.30,-.02,y)*(.25+.5*b)*.30;
ds*=.55+.95*D;float al=1.-exp(-ds*1.35);
float lg=clamp(.5+(a-.5)*.9+(b-.5)*.8+w1*.8,0.,1.);
vec3 cc=mix(mix(B,A,.25)*.85,mix(mix(C,A,.25),vec3(1),.30),smoothstep(.15,.85,lg));cc=mix(cc,mix(A,C,.3),.45*exp(-y*3.2));
al=clamp(al*.86+(h(g)-.5)/255.,0.,1.);o=vec4(cc*al,al);
"# },
Fx { id: "notemusica", name: "Note in volo", over: true, cat: "Effetti", src: r#"
o=vec4(0);float ce=mix(.32,1.,smoothstep(.12,.5,length(p*vec2(.72,1.))));
for(int i=0;i<15;i++){float k=float(i);if(k>5.+D*10.)break;float dz=fract(k*.382+.15),r=fract(k*.618+.13),r1=fract(k*.7549+.37),sz=.048+.052*dz*dz;
float tt=T*(.030+.014*r)*(.75+.5*dz)+k*.271+r1*.3,fy=fract(tt);if(abs(p.y+.64-1.28*fy)>sz*3.)continue;float id=mod(floor(tt),71.),r3=h(vec2(id,k+3.)),r4=fract(r3*57.31);
float sw=T*(.45+.15*r)+r1*6.283;vec2 ps=vec2((r3-.5)*1.72+.07*sin(sw)+.03*sin(sw*.47+2.),-.64+1.28*fy);
vec2 l=p-ps;float q2=dot(l,l);if(q2>sz*sz*9.)continue;
l=r2(.24*cos(sw)+(r4-.5)*.3)*l/sz;float e=1.3/(R.y*sz)+.16*abs(dz-.72)*abs(dz-.72)*2.2,d;
if(r4<.42){vec2 a=r2(.36)*(l-vec2(-.20,-.62));d=(length(a*vec2(1.,1.42))-.285)*.85;
d=min(d,max(abs(l.x-.055)-.030,max(-.60-l.y,l.y-.80)));
float fs=clamp((.80-l.y)/.92,0.,1.),xc=.075+.44*fs*(1.95-1.15*fs),th=.085*(1.-.85*fs)*smoothstep(-.02,.12,fs)+.012;d=min(d,max((abs(l.x-xc)-th)*.72,max(l.y-.80,-.12-l.y)));}
else if(r4<.80){vec2 a=r2(.36)*(l-vec2(-.56,-.62)),b=r2(.36)*(l-vec2(.34,-.50));d=min(length(a*vec2(1.,1.42))-.245,length(b*vec2(1.,1.42))-.245)*.85;
d=min(d,max(abs(l.x+.345)-.028,max(-.60-l.y,l.y-.62)));d=min(d,max(abs(l.x-.555)-.028,max(-.48-l.y,l.y-.74)));
float bm=l.y-.60-(l.x+.345)*.135;float bx=max(-.373-l.x,l.x-.583);d=min(d,max(abs(bm)-.072,bx));if(r3>.5)d=min(d,max(abs(bm+.215)-.055,bx));}
else{vec2 a=r2(.36)*(l-vec2(-.20,-.62));d=(length(a*vec2(1.,1.42))-.285)*.85;d=min(d,max(abs(l.x-.055)-.030,max(-.60-l.y,l.y-.78)));}
float m=smoothstep(e,-e,d),gw=exp(-max(d,0.)*3.6)*.30*smoothstep(3.,1.2,sqrt(q2)/sz);
vec3 ca=r<.34?A:r<.67?mix(A,C,.6):mix(B*1.6,C,.3);vec3 cc=mix(ca,mix(ca,vec3(1),.55),smoothstep(-.9,.9,l.y*.8-l.x*.5));cc+=C*.25*smoothstep(-.10,-.01,d)*step(0.,l.y-l.x*.3+.5);
float fd=smoothstep(0.,.12,fy)*smoothstep(1.,.85,fy)*ce*(.50+.45*dz);
float al=m*fd*.92;o=vec4(cc*al+ca*gw*fd*(1.-m)+o.rgb*(1.-al),al+gw*fd*.45*(1.-m)*(1.-o.a)+o.a*(1.-al));}
"# },
Fx { id: "cuori", name: "Cuori morbidi", over: true, cat: "Effetti", src: r#"
o=vec4(0);float ce=mix(.30,1.,smoothstep(.12,.52,length(p*vec2(.72,1.))));vec3 rs=mix(vec3(1.,.30,.45),A,.45);
for(int i=0;i<18;i++){float k=float(i);if(k>6.+D*12.)break;float dz=k/17.,r=fract(k*.618+.13),r1=fract(k*.7549+.37),sz=.022+.030*r+.060*dz*dz*dz;
float tt=T*(.032+.018*r)*(.7+.6*dz)+k*.271+r1*.4,fy=fract(tt);if(abs(p.y+.68-1.36*fy)>sz*2.75)continue;float id=mod(floor(tt),71.),r3=h(vec2(id,k+5.));
float sw=T*(.5+.2*r)+r1*6.283;vec2 ps=vec2((r3-.5)*1.78+.045*sin(sw),-.68+1.36*fy),l=p-ps;float q2=dot(l,l);if(q2>sz*sz*7.5)continue;
float bt=1.+.045*sin(T*2.1+r*20.);l=r2(.26*cos(sw)+(r1-.5)*.35)*l/(sz*bt);l.x/=.80+.20*abs(cos(sw*.6+r*5.));
float ax=sqrt(l.x*l.x+.004),yy=(l.y+.10)*1.06-.62*sqrt(ax)*(1.-.18*ax)+.10;
float d=sqrt(l.x*l.x*1.02+yy*yy)-.80;
float bl=1.3/(R.y*sz)+(dz>.82?.16:dz<.25?.12:.015);float m=smoothstep(bl,-bl,d),gw=exp(-max(d,0.)*3.2)*.26*smoothstep(2.7,1.3,sqrt(q2)/sz);
vec3 ca=mix(rs,r<.4?A:r<.7?mix(A,C,.5):mix(B*1.5,A,.3),.45);
float zn=clamp(1.-pow(clamp(1.+d/.80,0.,1.),2.),0.,1.),li=.50+.34*l.y+.36*sqrt(zn)-.12*l.x;
vec3 cc=ca*(.42+.75*li);vec2 hp=(r2(.6)*(l-vec2(-.36,.34)))*vec2(1.,1.9);cc+=mix(C,vec3(1),.55)*exp(-dot(hp,hp)*16.)*.55;cc+=mix(ca,C,.5)*smoothstep(-.16,-.0,d)*.22*(.5-.5*l.y);
float fd=smoothstep(0.,.1,fy)*smoothstep(1.,.86,fy)*ce*(dz>.82?.52:.55+.35*dz);
float al=m*fd;o=vec4(cc*al+ca*gw*fd*(1.-m)+o.rgb*(1.-al),al+gw*fd*.4*(1.-m)*(1.-o.a)+o.a*(1.-al));}
"# },
Fx { id: "glitter", name: "Polvere stellare", over: true, cat: "Effetti", src: r#"
vec3 ac=vec3(0),wh=mix(C,vec3(1),.45);float e=1./R.y;
float yc=-.30+.44*smoothstep(-.1,1.,p.x)-.02+.22*smoothstep(.1,-1.,p.x)+.05*sin(p.x*3.1+T*.16)+.03*sin(p.x*6.3-T*.12),y2=.40-.30*smoothstep(.1,1.,-p.x)+.04*sin(p.x*2.6-T*.14);
float wv=n(p*vec2(2.4,3.)+vec2(-T*.06,T*.02)),bw=.055+.10*wv;
float b1=exp(-pow((p.y-yc)/bw,2.)),b2=exp(-pow((p.y-y2)/(bw*.8),2.))*.55*smoothstep(.35,-.7,p.x),bd=b1+b2;
ac+=mix(A,mix(B*1.4,C,.3),wv)*(b1*.16+b2*.13)*(.35+1.1*n(p*vec2(5.,9.)+vec2(-T*.13,wv*3.)))*(.5+.9*D);
for(int i=0;i<5;i++){float k=float(i),sc=i==0?74.:i==1?52.:i==2?34.:i==3?19.:8.5;
vec2 q=r2(.35+k*.7)*p;q=q*sc+vec2(T*(.34-.03*k),T*.10*sin(k*2.))*(1.+k*.05)+.5*sin(q.yx*5.+T*.12+k);vec2 id=floor(q),l=fract(q)-.5;id=mod(id,211.)+k*7.;float r=h(id+1.7),r1=h(id.yx+9.3);
l+=(vec2(r1,h(id+33.1))-.5)*.6;float th=i==4?.80-.20*D:mix(.985,.42,clamp(bd*(.45+.85*D),0.,1.))-.06*D;if(r<th)continue;
float tw=.5+.5*sin(T*(1.1+1.5*r1)+r1*70.);tw=tw*tw*(.35+.65*tw);float px=sc*e,d=length(l),rd=i<3?.075+.10*r1:.06;
vec3 cc=r1<.35?A:r1<.75?wh:mix(B*1.6,C,.4);
float s=smoothstep(rd+px*.8,max(rd-px*1.2,0.)*.3,d)*(.22+1.1*tw);
if(i>2){vec2 m=abs(l);float sz=i==4?.36:.34;float cr=exp(-m.x*m.y*(i==4?900.:420.))*smoothstep(sz,0.,max(m.x,m.y));s=(exp(-d*d*(i==4?900.:330.))*1.2+cr*cr*.9+exp(-d*(i==4?17.:12.))*.25*smoothstep(.45,.1,d))*tw*(i==4?smoothstep(.16,.55,length(p*vec2(.7,1.))):1.);}
ac+=mix(cc,wh,tw*.5)*s*(i<3?.75:1.);}
ac=ac/(1.+ac*.2);ac=max(ac,0.);o=vec4(ac,min(max(ac.r,max(ac.g,ac.b))*.55,1.));
"# },
Fx { id: "vhsretro", name: "Nastro VHS", over: true, cat: "Effetti", src: r#"
float pr=max(3.,floor(R.y/300.+.5)),e=1./R.y;float sl=.5+.5*cos(g.y/pr*6.28318),k0=mod(floor(T*8.),97.),k1=mod(floor(T*8.)+1.,97.),wf=smoothstep(0.,1.,fract(T*8.));
float dk=sl*(.10+.20*D);vec3 ac=vec3(0);float ed=smoothstep(.42,.98,abs(p.x));
float ln=floor(g.y/pr);vec2 gp=vec2(p.x*150.,ln);
float ns=mix(n(gp*vec2(1.,1.3)+k0*vec2(13.1,7.7)),n(gp*vec2(1.,1.3)+k1*vec2(13.1,7.7)),wf);
ac+=mix(C,vec3(1),.5)*max(ns-.60,0.)*(.07+.15*D);
for(int i=0;i<2;i++){float k=float(i),t=fract(T*(.045+.018*k)+k*.55),y0=.62-1.24*t,bh=i==0?.050:.022,d=(p.y-y0)/bh;float bn=exp(-d*d)*smoothstep(0.,.08,t)*smoothstep(1.,.92,t);
float jt=n(vec2(ln*.37,mix(k0,k0,1.)*3.1))*.5;float st=n(vec2(p.x*9.+jt*9.+k0*1.7,ln*.83)),s1=n(vec2(p.x*9.+jt*9.+k1*1.7,ln*.83+.01));st=mix(st,s1,wf);
float ss=smoothstep(.50,.80,st)*(.35+.65*ns);ac+=(mix(C,vec3(1),.4)*ss*.50+mix(A,B,.5+.5*sin(p.x*3.+k))*.16)*bn*(i==0?1.:.7)*(.35+.9*D);dk+=bn*.13;}
float wb=.006*sin(p.y*9.+T*.7)+.004*n(vec2(p.y*40.,T*2.));
float xl=p.x+.5*R.x/R.y+wb,xr=.5*R.x/R.y-p.x+wb;
ac+=mix(A,vec3(1.,.15,.35),.45)*(exp(-xl*26.)*.42+exp(-max(xr-.02,0.)*40.)*.22)+mix(B*1.3,vec3(.1,.8,1.),.45)*(exp(-xr*26.)*.42+exp(-max(xl-.02,0.)*40.)*.22);
ac+=mix(A,B,.5+.5*sin(p.y*4.-T*.3))*ed*ed*.10;
float bt=smoothstep(.055,.0,p.y+.5);float b0=n(vec2(p.x*5.+k0,ln*1.7)),bb=n(vec2(p.x*5.+k1,ln*1.7));ac+=mix(C,vec3(1),.4)*smoothstep(.45,.9,mix(b0,bb,wf))*bt*.42*(.4+D);dk+=bt*.25;
dk+=.34*ed*ed+.22*smoothstep(.33,.52,abs(p.y));
ac*=1.-.35*sl;float hi=max(ac.r,max(ac.g,ac.b))*.6;o=vec4(ac,clamp(hi+dk*(1.-hi),0.,1.));
"# },
Fx { id: "bordoluce", name: "Onde ai bordi", over: true, cat: "Effetti", src: r#"
vec2 b=vec2(.5*R.x/R.y,.5),q=abs(p)-b+.06;float ed=.06-(length(max(q,0.))+min(max(q.x,q.y),0.));
vec2 q2=abs(p)/b;q2*=q2;q2*=q2;float ei=(1.-pow(dot(q2,q2)+1e-6,.125))*.62,an=atan(p.y*1.35+1e-5,p.x);vec3 ac=vec3(0);vec2 dr=vec2(cos(an),sin(an));
for(int i=0;i<4;i++){float k=float(i),sg=i==1||i==3?-1.:1.,t=T*(.16+.035*k)*sg+k*1.7;
float w=.48+.24*sin(an*2.+t*1.9+k)+.16*sin(an*3.-t*1.3+k*2.1)+.18*(n(dr*1.9+vec2(t*.6,k*5.))-.5)*2.;w=max(w,.03);
float wd=(.016+.060*w*w)*(.55+1.0*D)*(1.+.35*k);
float em=max(ei,0.),x=em/wd;vec3 ca=k<.5?A:k<1.5?mix(B*1.6,A,.15):k<2.5?C:mix(A,C,.4);
ac+=ca*(exp(-x*1.5)*.34+exp(-x*x*.9)*.13)*w*(i==2?.62:1.)*1.15;
float cr=em-wd*(1.15+.4*sin(an*3.+t*2.2+k*1.3));ac+=mix(ca,C,.3)*exp(-abs(cr)*(150.-20.*k))*.17*w*smoothstep(0.,.02,em);}
float rn=.5+.5*sin(an*2.-T*.5+1.3*sin(an+T*.2));ac+=mix(A,C,.65)*exp(-max(ed,0.)*(230.))*(.25+.75*rn*rn)*.62;
ac=ac/(1.+ac*.42);ac+=(h(g)-.5)/200.*smoothstep(.02,.06,ac.g);ac=max(ac,0.);o=vec4(ac,min(max(ac.r,max(ac.g,ac.b))*.62,1.));
"# },
];
