import './style.css';
import {Game} from '@/game';

const app = document.getElementById('app')!;
const game = new Game(app);

game.start();

window.addEventListener('beforeunload', () => game.stop());
