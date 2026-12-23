import {test,expect} from '@playwright/test';
const output=process.env.FLOOR_SCREENSHOTS||'../../artifacts/consumer-47-qa/web-auth/';
test('AUTH01 legacy auth closed and anonymous identity cannot be set',async({request})=>{
  const result=await request.post('/api/v1/auth/login',{data:{username:'admin',password:'not-a-password'}});
  expect(result.status()).toBe(403);
  expect((await request.post('/api/v1/auth/password',{data:{password:'not-a-password'}})).status()).toBe(401);
  const options=await request.get('/api/v1/auth/options');
  const {google}=await options.json();
  expect(typeof google).toBe('boolean');
  const start=await request.post('/api/v1/auth/google/start',{data:{}});
  expect(start.status()).toBe(google?200:503);
  if(google){
    const info=await start.json();
    expect(Object.keys(info).sort()).toEqual(['browser','state','url']);
    const link=new URL(info.url);
    expect(link.origin).toBe('https://accounts.google.com');
    expect(link.searchParams.get('redirect_uri')).toBe('http://127.0.0.1:5174/');
    expect(link.searchParams.get('code_challenge')).toHaveLength(43);
    expect(link.searchParams.get('scope')).toBe('openid email');
    expect((await request.post('/api/v1/auth/google/finish',{data:{code:'invalid',browser:info.browser,state:info.browser}})).status()).toBe(401);
  }
});
test('AUTH02 unavailable provider and cancellation do not expose a login fallback',async({page})=>{
  await page.route('**/auth/options',route=>route.fulfill({json:{google:false}}));
  await page.goto('/?error=access_denied&state=invalid');
  await expect(page.getByRole('alert')).toContainText('hủy xác minh');
  await expect(page.getByRole('button',{name:'Tiếp tục với Google'})).toBeDisabled();
  await expect(page.getByRole('button',{name:'Đăng nhập',exact:true})).toBeDisabled();
  await expect(page.locator('[name=username]')).toHaveCount(0);
  await expect(page.getByLabel('Gmail',{exact:true})).toHaveAttribute('placeholder','Your Gmail');
  await expect(page.getByLabel('Password',{exact:true})).toHaveAttribute('placeholder','Your password');
  expect(new URL(page.url()).search).toBe('');
  await page.goto('/');
  await expect(page.getByText(/chưa sẵn sàng/)).toBeVisible();
  await page.screenshot({path:output+'unavailable.png'});
  await page.setViewportSize({width:390,height:844});
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  await page.screenshot({path:output+'unavailable-mobile.png'});
});
test('AUTH03 unmatched callback never reaches backend, redirect is restricted to Google',async({page})=>{
  let finishes=0;
  await page.route('**/auth/options',route=>route.fulfill({json:{google:true}}));
  await page.route('**/auth/google/finish',route=>{finishes++;return route.abort();});
  await page.route('**/auth/google/start',route=>route.fulfill({json:{url:'https://invalid.example/',state:'other',browser:'fake'}}));
  await page.goto('/?code=demo&state=mismatch');
  await expect(page.getByRole('alert')).toContainText('không khớp');
  expect(finishes).toBe(0);
  await page.getByRole('button',{name:'Tiếp tục với Google'}).click();
  await expect(page.getByRole('alert')).toContainText('Địa chỉ đăng nhập không khớp');
  expect(new URL(page.url()).pathname).toBe('/');
});
test('AUTH05 school email reaches the same password endpoint as Gmail',async({page})=>{
  await page.route('**/auth/options',route=>route.fulfill({json:{google:true}}));
  await page.route('**/auth/gmail',route=>route.fulfill({status:401,json:{message:'Chưa xác minh tài khoản'}}));
  await page.goto('/');
  await page.getByLabel('Gmail',{exact:true}).fill('student.1@eaut.edu.vn');
  await page.getByLabel('Password',{exact:true}).fill('fixture-only');
  const sent=page.waitForRequest(req=>req.url().endsWith('/auth/gmail')&&req.method()==='POST');
  await page.getByRole('button',{name:'Đăng nhập',exact:true}).click();
  expect((await sent).postDataJSON().gmail).toBe('student.1@eaut.edu.vn');
  await expect(page.getByRole('alert')).toBeVisible();
  await expect(page.getByRole('heading',{name:'Đăng nhập'})).toBeVisible();
});
test('AUTH04 first login callback runs once and validates password confirmation',async({page})=>{
  let calls=0;
  await page.route('**/auth/options',route=>route.fulfill({json:{google:true}}));
  await page.route('**/auth/google/finish',route=>{calls++;return route.fulfill({json:{token:'fixture-only',has_password:false}});});
  await page.goto('/');
  await page.evaluate(()=>sessionStorage.setItem('techsupply.google',JSON.stringify({state:'ok',browser:'mock'})));
  await page.goto('/?code=demo&state=ok');
  await expect(page.getByRole('heading',{name:'Đặt mật khẩu TechSupply'})).toBeVisible();
  expect(calls).toBe(1);
  expect(await page.evaluate(()=>sessionStorage.getItem('techsupply.google'))).toBeNull();
  await page.fill('[name=password]','example-fixture');
  await page.fill('[name=confirm]','example-mismatch');
  await page.getByRole('button',{name:'Lưu và vào kho'}).click();
  await expect(page.getByRole('alert')).toContainText('chưa khớp');
});

test('AUTH06 only staff sign-in is available and a pending portal callback is discarded',async({page})=>{
  const requests:string[]=[];
  page.on('request',request=>requests.push(new URL(request.url()).pathname));
  await page.goto('/');
  await expect(page.getByRole('heading',{name:'Đăng nhập'})).toBeVisible();
  await expect(page.getByRole('button',{name:'Tiếp tục với Google'})).toBeVisible();
  await expect(page.getByText(/Khách hàng|Nội bộ kho|Đơn hàng của tôi/i)).toHaveCount(0);
  await page.evaluate(()=>sessionStorage.setItem('techsupply.google',JSON.stringify({state:'old',browser:'old',customer:true})));
  await page.goto('/?code=demo&state=old');
  await expect(page.getByRole('alert')).toContainText('không khớp');
  expect(await page.evaluate(()=>sessionStorage.getItem('techsupply.google'))).toBeNull();
  expect(requests.filter(path=>path.includes('/customer/')||path.endsWith('/auth/google/finish'))).toEqual([]);
});
test('AUTH07 password form precedes Google on desktop and mobile',async({page})=>{
  await page.route('**/auth/options',route=>route.fulfill({json:{google:true}}));
  await page.goto('/');
  const google=page.getByRole('button',{name:'Tiếp tục với Google'});
  await expect(google).toBeEnabled();
  await expect(page.getByText(/Lần đầu sử dụng/)).toHaveCount(0);
  for(const width of [1440,390,320]){
    await page.setViewportSize({width,height:800});
    const controls=[page.getByLabel('Gmail',{exact:true}),page.getByLabel('Password',{exact:true}),
      page.getByRole('button',{name:'Đăng nhập',exact:true}),page.getByText('hoặc',{exact:true}),google];
    let bottom=0;
    for(const control of controls){
      const bounds=await control.boundingBox();
      if(!bounds)throw new Error('Missing login control');
      expect(bounds.y).toBeGreaterThanOrEqual(bottom);
      bottom=bounds.y+bounds.height;
    }
    expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  }
  await page.route('**/auth/google/start',route=>route.fulfill({status:503,json:{error:{message:'Google chưa sẵn sàng'}}}));
  await page.getByRole('button',{name:'Quên mật khẩu?'}).click();
  await expect(page.getByRole('alert')).toHaveText('Google chưa sẵn sàng');
});
test('AUTH08 login password visibility keeps the value and does not submit',async({page})=>{
  let submits=0;
  await page.route('**/auth/options',route=>route.fulfill({json:{google:true}}));
  await page.route('**/auth/gmail',route=>{submits++;return route.fulfill({status:401,json:{}});});
  await page.goto('/');
  const password=page.getByLabel('Password',{exact:true});
  await page.getByLabel('Gmail',{exact:true}).fill('example@gmail.com');
  await password.fill('x'.repeat(128));
  await expect(password).toHaveAttribute('type','password');
  await page.getByRole('button',{name:'Hiện mật khẩu',exact:true}).click();
  await expect(password).toBeFocused();
  await expect(password).toHaveAttribute('type','text');
  await expect(password).toHaveAttribute('autocomplete','current-password');
  await page.getByRole('button',{name:'Ẩn mật khẩu',exact:true}).press('Space');
  await expect(password).toHaveAttribute('type','password');
  await expect(password).toHaveValue('x'.repeat(128));
  expect(submits).toBe(0);
  await password.press('Enter');
  await expect(page.getByRole('alert')).toBeVisible();
  expect(submits).toBe(1);
});
test('AUTH09 new and repeated passwords toggle independently on a narrow screen',async({page})=>{
  await page.setViewportSize({width:320,height:640});
  await page.route('**/auth/options',route=>route.fulfill({json:{google:true}}));
  await page.route('**/auth/google/finish',route=>route.fulfill({json:{token:'fixture-only',has_password:false}}));
  await page.goto('/');
  await page.evaluate(()=>sessionStorage.setItem('techsupply.google',JSON.stringify({state:'ok',browser:'mock'})));
  await page.goto('/?code=demo&state=ok');
  const password=page.getByLabel('Mật khẩu TechSupply',{exact:true});
  const confirm=page.getByLabel('Nhập lại mật khẩu',{exact:true});
  await expect(password).toHaveAttribute('type','password');
  await expect(confirm).toHaveAttribute('type','password');
  await password.fill('example-fixture');
  await confirm.fill('example-mismatch');
  await page.getByRole('button',{name:'Hiện mật khẩu nhập lại'}).click();
  await expect(confirm).toHaveAttribute('type','text');
  await expect(password).toHaveAttribute('type','password');
  await page.getByRole('button',{name:'Hiện mật khẩu',exact:true}).click();
  await page.getByRole('button',{name:'Ẩn mật khẩu nhập lại'}).click();
  await expect(password).toHaveAttribute('type','text');
  await expect(confirm).toHaveAttribute('type','password');
  await expect(confirm).toHaveValue('example-mismatch');
  await expect(password).toHaveValue('example-fixture');
  await expect(page.getByRole('alert')).toHaveCount(0);
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  await page.getByRole('button',{name:'Lưu và vào kho'}).click();
  await expect(page.getByRole('alert')).toContainText('chưa khớp');
});
