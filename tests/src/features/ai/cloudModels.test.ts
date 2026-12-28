import {
  CLOUD_MODELS,
  DEFAULT_CLOUD_MODEL_ID,
  listCloudModels,
  resolveCloudModel,
} from '@/src/features/ai/services/cloudModels';

const ids = (models: { id: string }[]) => models.map(({ id }) => id);

describe('listCloudModels', () => {
  it('offers the models of the service in use', () => {
    expect(ids(listCloudModels('zai', 'glm-5.3-flash'))).toEqual([
      'glm-5.3-flash',
      'glm-5.3',
      'glm-5.4',
    ]);
  });

  it('keeps a model set for the build that is not on the list', () => {
    expect(ids(listCloudModels('zai', 'glm-custom'))).toEqual([
      'glm-custom',
      'glm-5.3-flash',
      'glm-5.3',
      'glm-5.4',
    ]);
    expect(ids(listCloudModels('openrouter', 'some/model'))).toEqual([
      'some/model',
    ]);
  });
});

describe('resolveCloudModel', () => {
  it('returns the chosen model', () => {
    const last = CLOUD_MODELS[CLOUD_MODELS.length - 1]!;
    expect(resolveCloudModel(last.id)).toBe(last);
  });

  it('falls back to the default without a choice or for an unknown one', () => {
    expect(resolveCloudModel(null).id).toBe(DEFAULT_CLOUD_MODEL_ID);
    expect(resolveCloudModel('other/service').id).toBe(DEFAULT_CLOUD_MODEL_ID);
  });
});
