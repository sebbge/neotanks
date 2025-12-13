import './style.css';
import {Game} from './game/Game';

const app = document.getElementById('app')!;
const canvas = document.createElement('canvas');
canvas.id = 'game';
app.appendChild(canvas);

const game = new Game(canvas);
game.start();

window.addEventListener('beforeunload', () => {
  game.stop();
});
