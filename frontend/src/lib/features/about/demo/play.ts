import * as chats from './playChats.ts';
import * as places from './playPlaces.ts';
import * as posts from './playPosts.ts';
import type { SceneName } from './scenes.ts';
import type { Steps } from './steps.ts';

export const PLAYS: Record<SceneName, Steps> = { ...posts, ...places, ...chats };
