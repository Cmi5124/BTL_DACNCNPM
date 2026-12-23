import {test} from '@playwright/test';
import {existsSync,readFileSync} from 'node:fs';

export function credentials(user:string):{gmail:string;password:string}{
  const file='../../.secrets/consumer-auth/qa.json';
  const data=process.env.CONSUMER_QA_USERS || (existsSync(file)?readFileSync(file,'utf8'):'{}');
  const account=JSON.parse(data)[user];
  test.skip(!account?.gmail||!account.password,'Cần tài khoản kiểm thử đã liên kết Google cho '+user);
  return account;
}
