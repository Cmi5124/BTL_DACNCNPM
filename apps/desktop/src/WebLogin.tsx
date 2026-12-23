import { useEffect, useRef, useState, type FormEvent } from 'react';
import { Boxes, ArrowRight, Eye, EyeOff, LockKeyhole } from 'lucide-react';
import { api, setSession, type Actor } from './api';
import { Button } from './components/ui/button';
import './webLogin.css';


const storageKey='techsupply.google';
type Grant={token:string;has_password:boolean};
const failure=(e:unknown)=>e instanceof Error?e.message:'Không thể đăng nhập. Hãy thử lại.';

function PasswordInput({name,setup}:{name:'password'|'confirm';setup:boolean}){
  const [visible,setVisible]=useState(false);
  const confirm=name==='confirm';
  const action=(visible?'Ẩn':'Hiện')+(confirm?' mật khẩu nhập lại':' mật khẩu');
  return <div className="web-password-control">
    <input id={`web-${name}`} name={name} type={visible?'text':'password'}
      autoComplete={setup?'new-password':'current-password'} autoCapitalize="none" autoCorrect="off" spellCheck={false}
      required minLength={confirm?undefined:setup?12:1} maxLength={128}
      placeholder={confirm?undefined:setup?'Ít nhất 12 ký tự':'Your password'}/>
    <button type="button" aria-label={action} aria-controls={`web-${name}`} title={action}
      onMouseDown={event=>event.preventDefault()} onClick={()=>setVisible(current=>!current)}>
      {visible?<EyeOff size={18} aria-hidden="true"/>:<Eye size={18} aria-hidden="true"/>}
    </button>
  </div>;
}

export async function startGoogle(reset=false){
  const flow=await api<{url:string;browser:string;state:string}>('/auth/google/start','POST',{});
  const url=new URL(flow.url);
  if(url.origin!=='https://accounts.google.com'||url.pathname!=='/o/oauth2/v2/auth'
    ||url.searchParams.get('state')!==flow.state||url.searchParams.get('redirect_uri')!==window.location.origin+'/')
    throw new Error('Địa chỉ đăng nhập không khớp cấu hình của ứng dụng.');
  sessionStorage.setItem(storageKey,JSON.stringify({browser:flow.browser,state:flow.state,reset}));
  window.location.assign(url);
}

export default function WebLogin({onLogin}:{onLogin:(actor:Actor)=>void}) {
  const [ready,setReady]=useState<boolean|null>(null);
  const [busy,setBusy]=useState(false);
  const [error,setError]=useState('');
  const [setup,setSetup]=useState(false);
  const started=useRef(false);
  useEffect(()=>{
    function expired(){setSetup(false);setError('Phiên đã hết hạn. Vui lòng đăng nhập lại.');}
    window.addEventListener('session-expired',expired);
    return ()=>window.removeEventListener('session-expired',expired);
  },[]);

  async function check(){
    setReady(null);
    try {setReady((await api<{google:boolean}>('/auth/options')).google===true);}
    catch {setReady(false);}
  }
  async function enter(){
    try {
      onLogin(await api<Actor>('/auth/me'));
    }
    catch(e){setSession('');setSetup(false);throw e;}
  }
  async function run(task:()=>Promise<void>){
    setError('');setBusy(true);
    try {await task();} catch(e){setError(failure(e));} finally{setBusy(false);}
  }
  useEffect(()=>{
    if(started.current)return;
    started.current=true;
    const params=new URLSearchParams(window.location.search);
    void check();
    if(!params.has('code')&&!params.has('error')&&!params.has('state'))return;
    window.history.replaceState(null,'',window.location.pathname);
    void run(async()=>{
      const saved=sessionStorage.getItem(storageKey);
      sessionStorage.removeItem(storageKey);
      if(params.has('error'))throw new Error('Đã hủy xác minh Google. Bạn có thể thử lại.');
      const flow=saved?JSON.parse(saved):null;
      const code=params.get('code');
      if(!flow?.browser||flow.customer||!code||!flow.state||flow.state!==params.get('state'))
        throw new Error('Phiên xác minh không khớp. Hãy đăng nhập lại từ tab này.');
      const result=await api<Grant>('/auth/google/finish','POST',{code,state:flow.state,browser:flow.browser});
      setSession(result.token);
      if(!result.has_password||flow.reset)setSetup(true);
      else await enter();
    });
  },[]);
  function google(reset=false){ void run(()=>startGoogle(reset)); }
  function submit(event:FormEvent<HTMLFormElement>){
    event.preventDefault();
    const form=new FormData(event.currentTarget);
    const password=String(form.get('password')||'');
    void run(async()=>{
      if(setup){
        if(password!==form.get('confirm'))throw new Error('Hai mật khẩu chưa khớp.');
        if(!password.trim()||new TextEncoder().encode(password).length>128)
          throw new Error('Mật khẩu không được để trống hoặc dài quá 128 byte.');
        await api('/auth/password','POST',{password});
      }else{
        const {token}=await api<Grant>('/auth/gmail','POST',{gmail:form.get('gmail'),password});
        setSession(token);
      }
      await enter();
    });
  }
  return <main className="login-page consumer-login web-login">
    <section className="login-story"><div className="brand"><Boxes size={30}/><b>TechSupply</b></div>
      <div><h1>TechSupply</h1><p>Quản lý kho hàng tiêu dùng</p></div><div/>
    </section>
    <section className="login-form"><div>
      <h2>{setup?'Đặt mật khẩu TechSupply':'Đăng nhập'}</h2>
      {setup&&<p>Bạn đã xác minh với Google. Đặt mật khẩu riêng cho TechSupply để lần sau có thể đăng nhập bằng email và mật khẩu hoặc tiếp tục dùng Google.</p>}
      <form key={setup?'setup':'login'} onSubmit={submit}>
        {!setup&&<label>Gmail<input name="gmail" type="email" autoComplete="username" placeholder="Your Gmail" required maxLength={128}/></label>}
        <div className="web-password">
          <label htmlFor="web-password">{setup?'Mật khẩu TechSupply':'Password'}</label>
          <PasswordInput name="password" setup={setup}/>
          {!setup&&ready&&<button type="button" className="web-reset" disabled={busy} onClick={()=>google(true)}>Quên mật khẩu?</button>}
        </div>
        {setup&&<div className="web-password">
          <label htmlFor="web-confirm">Nhập lại mật khẩu</label>
          <PasswordInput name="confirm" setup/>
        </div>}
        {error&&<p className="error" role="alert">{error}</p>}
        <Button disabled={busy||(!setup&&!ready)} type="submit">{busy?'Đang xác thực…':setup?'Lưu và vào kho':'Đăng nhập'}<ArrowRight size={16}/></Button>
      </form>
      {setup?<Button variant="ghost" disabled={busy} onClick={()=>void run(enter)}>Bỏ qua và vào kho</Button>:<>
        <div className="login-alternative">hoặc</div>
        <Button type="button" variant="outline" className="google-login" disabled={!ready||busy} onClick={()=>google()}>
          <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true"><path fill="#4285F4" d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92a5.06 5.06 0 0 1-2.2 3.32v2.76h3.57c2.09-1.92 3.27-4.75 3.27-8.09Z"/><path fill="#34A853" d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.76c-.99.66-2.25 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84A11 11 0 0 0 12 23Z"/><path fill="#FBBC05" d="M5.84 14.11a6.6 6.6 0 0 1 0-4.22V7.05H2.18a11 11 0 0 0 0 9.9Z"/><path fill="#EA4335" d="M12 5.36c1.62 0 3.06.56 4.2 1.64l3.15-3.15A10.55 10.55 0 0 0 12 1a11 11 0 0 0-9.82 6.05l3.66 2.84C6.71 7.29 9.14 5.36 12 5.36Z"/></svg>
          Tiếp tục với Google
        </Button>
        {ready===false&&<div className="web-unavailable" role="status"><LockKeyhole size={17}/><span>Đăng nhập chưa sẵn sàng. Quản trị viên cần kiểm tra kết nối Google.</span><button onClick={()=>void check()}>Thử lại</button></div>}
      </>}
    </div></section>
  </main>;
}
