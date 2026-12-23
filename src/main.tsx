import '@fontsource-variable/montserrat';
import '@/theme/tokens.css';
import '@/theme/base.css';
import '@/theme/components.css';

import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { App } from '@/app/App';

const container = document.getElementById('root');

if (!container) {
  throw new Error('SONO could not find the #root element in index.html.');
}

createRoot(container).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
