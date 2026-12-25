import { CHAT_ANSWERS } from './answersChats.ts';
import { PLACE_ANSWERS } from './answersPlaces.ts';
import { POST_ANSWERS } from './answersPosts.ts';
import type { Answer } from './sampleState.ts';

/** The first that fits answers. A question that is not here gets an empty list. */
export const ANSWERS: Answer[] = [...POST_ANSWERS, ...PLACE_ANSWERS, ...CHAT_ANSWERS];
