const STORAGE_KEY = 'preferred-theme';

const PALETTES: Record<Theme.Name, Theme.Palette> = {
  light: {
    background: '#c4c4cd',
    grid: '0, 0, 0',
    gridAlpha: 0.2,
    outside: 'rgba(0, 0, 0, 0.2)',
    minimap: 'rgba(205, 205, 205, 0.82)',
    statsText: '#777',
    statsOutline: '#f0f0eb',
    statsHeader: '#555',
    statsHeaderOutline: '#eee',
    tone: 0,
    edge: 0.75,
    glow: 0.1,
    shade: 0.3,
  },
  dark: {
    background: '#1e1e22',
    grid: '255, 255, 255',
    gridAlpha: 0.08,
    outside: 'rgba(0, 0, 0, 0.3)',
    minimap: 'rgba(38, 38, 46, 0.85)',
    statsText: '#b4b4c0',
    statsOutline: '#1e1e24',
    statsHeader: '#e6e6ec',
    statsHeaderOutline: '#1e1e24',
    tone: 0.25,
    edge: 0.7,
    glow: 0.01,
    shade: 0.75,
  },
};

export class Theme {
  private static current: Theme.Name = document.documentElement.dataset.theme === 'dark' ? 'dark' : 'light';

  public static get dark(): boolean {
    return this.current === 'dark';
  }

  public static get palette(): Theme.Palette {
    return PALETTES[this.current];
  }

  public static toggle() {
    this.set(this.dark ? 'light' : 'dark');
  }

  public static set(name: Theme.Name) {
    this.current = name;
    document.documentElement.dataset.theme = name;
    localStorage.setItem(STORAGE_KEY, name);
  }
}
export namespace Theme {
  export type Name = 'light' | 'dark';

  export interface Palette {
    background: string;
    grid: string;
    gridAlpha: number;
    outside: string;
    minimap: string;
    statsText: string;
    statsOutline: string;
    statsHeader: string;
    statsHeaderOutline: string;
    tone: number;
    edge: number;
    glow: number;
    shade: number;
  }
}
