import { AI } from '@/src/shared/config/constants';

export interface CloudModel {
  id: string;
  name: string;
  description: string;
}

/**
 * Z.AI answers requests for older models with one of these, and other models
 * are not part of its coding plan or put unimportant mail first.
 */
const MODELS: Record<typeof AI.backend, CloudModel[]> = {
  zai: [
    {
      id: 'glm-5.3-flash',
      name: 'GLM-5.3 Flash',
      description:
        'Uses the least of your Z.AI plan. Less careful when it sorts mail.',
    },
    {
      id: 'glm-5.3',
      name: 'GLM-5.3',
      description: 'Sorts mail more carefully. Uses the most of your plan.',
    },
    {
      id: 'glm-5.4',
      name: 'GLM-5.4',
      description:
        'The newest model. Also careful, but slower. Uses less of your plan than GLM-5.3.',
    },
  ],
  openrouter: [],
};

export function listCloudModels(
  backend: typeof AI.backend,
  defaultId: string,
): CloudModel[] {
  const models = MODELS[backend];
  if (models.some(({ id }) => id === defaultId)) return models;
  return [
    {
      id: defaultId,
      name: defaultId,
      description: 'Set when the app was built.',
    },
    ...models,
  ];
}

export const DEFAULT_CLOUD_MODEL_ID = AI[AI.backend].model;
export const CLOUD_MODELS = listCloudModels(AI.backend, DEFAULT_CLOUD_MODEL_ID);

/** A choice made for another service, or one no longer offered, is ignored. */
export const resolveCloudModel = (id: string | null): CloudModel =>
  CLOUD_MODELS.find((model) => model.id === id) ??
  CLOUD_MODELS.find((model) => model.id === DEFAULT_CLOUD_MODEL_ID)!;
