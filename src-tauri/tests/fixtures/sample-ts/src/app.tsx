import { helper } from '@app/utils';
import React from 'react';
import * as Button from '@app/components/Button';
import { helper as aliased } from './utils.ts';
import { missing } from './does-not-exist';
import './side-effect';

export { helper as reexported } from '@app/utils';
export * from './all-missing';

const Lazy = () => import('./lazy');
const Unknown = () => import(moduleName);

export function App(): JSX.Element {
  return <Button.default />;
}
