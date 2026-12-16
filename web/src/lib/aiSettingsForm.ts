import type { AiProvider, CategorizationEngine, Effort, Preferences, PreferencesPatch } from '@/api/types'

/** The AI page's editable fields, as typed (numbers as text). */
export interface AiSettingsForm {
  ai_enabled: boolean
  ai_provider: AiProvider
  ollama_url: string
  summaries_enabled: boolean
  summaries_model: string
  summaries_context_length: string
  summaries_temperature: string
  summaries_thinking: boolean
  summaries_prompt: string
  categorization_enabled: boolean
  categorization_without_summary: boolean
  categorization_engine: CategorizationEngine
  openrouter_categorization_model: string
  openrouter_categorization_threshold: string
  categorization_model: string
  categorization_context_length: string
  /** Auto: the daemon sizes the context from the categories. */
  categorization_context_length_auto: boolean
  categorization_temperature: string
  categorization_thinking: boolean
  categorization_prompt: string
  anthropic_summaries_model: string
  anthropic_summaries_effort: Effort
  anthropic_categorization_model: string
  anthropic_categorization_effort: Effort
  tagging_enabled: boolean
  tagging_model: string
  tagging_context_length: string
  anthropic_tagging_model: string
  anthropic_tagging_effort: Effort
  openai_summaries_model: string
  openai_summaries_effort: Effort
  openai_categorization_model: string
  openai_categorization_effort: Effort
  openai_tagging_model: string
  openai_tagging_effort: Effort
}

/** The form showing `preferences`. */
export function formFrom(preferences: Preferences): AiSettingsForm {
  return {
    ai_enabled: preferences.ai_enabled,
    ai_provider: preferences.ai_provider,
    ollama_url: preferences.ollama_url ?? '',
    summaries_enabled: preferences.summaries_enabled,
    summaries_model: preferences.summaries_model,
    summaries_context_length: String(preferences.summaries_context_length),
    summaries_temperature: String(preferences.summaries_temperature),
    summaries_thinking: preferences.summaries_thinking,
    summaries_prompt: preferences.summaries_prompt,
    categorization_enabled: preferences.categorization_enabled,
    categorization_without_summary: preferences.categorization_without_summary,
    categorization_engine: preferences.categorization_engine,
    openrouter_categorization_model: preferences.openrouter_categorization_model ?? '',
    openrouter_categorization_threshold: String(preferences.openrouter_categorization_threshold),
    categorization_model: preferences.categorization_model,
    categorization_context_length: String(preferences.categorization_context_length),
    categorization_context_length_auto: preferences.categorization_context_length_is_auto,
    categorization_temperature: String(preferences.categorization_temperature),
    categorization_thinking: preferences.categorization_thinking,
    categorization_prompt: preferences.categorization_prompt,
    anthropic_summaries_model: preferences.anthropic_summaries_model,
    anthropic_summaries_effort: preferences.anthropic_summaries_effort,
    anthropic_categorization_model: preferences.anthropic_categorization_model,
    anthropic_categorization_effort: preferences.anthropic_categorization_effort,
    tagging_enabled: preferences.tagging_enabled,
    tagging_model: preferences.tagging_model,
    tagging_context_length: String(preferences.tagging_context_length),
    anthropic_tagging_model: preferences.anthropic_tagging_model,
    anthropic_tagging_effort: preferences.anthropic_tagging_effort,
    openai_summaries_model: preferences.openai_summaries_model ?? '',
    openai_summaries_effort: preferences.openai_summaries_effort,
    openai_categorization_model: preferences.openai_categorization_model ?? '',
    openai_categorization_effort: preferences.openai_categorization_effort,
    openai_tagging_model: preferences.openai_tagging_model ?? '',
    openai_tagging_effort: preferences.openai_tagging_effort,
  }
}

/**
 * The fields of `form` that differ from `saved`, as a patch; without a
 * section's thinking when its model can't think (`summariesThinking` or
 * `categorizationThinking` false). A number field that doesn't hold one (empty included) is `NaN`, for the
 * caller to refuse: JSON would send it as `null`, which the daemon reads as
 * unchanged.
 */
export function changedFields(
  saved: Preferences,
  form: AiSettingsForm,
  {
    summariesThinking,
    categorizationThinking,
  }: { summariesThinking: boolean; categorizationThinking: boolean } = {
    summariesThinking: true,
    categorizationThinking: true,
  },
): PreferencesPatch {
  const current: PreferencesPatch = {
    ai_enabled: form.ai_enabled,
    ai_provider: form.ai_provider,
    // The daemon stores the URL without trailing slashes: compare it the same way.
    ollama_url: form.ollama_url.trim().replace(/\/+$/, ''),
    summaries_enabled: form.summaries_enabled,
    summaries_model: form.summaries_model,
    summaries_context_length: toNumber(form.summaries_context_length),
    summaries_temperature: toNumber(form.summaries_temperature),
    summaries_thinking: summariesThinking ? form.summaries_thinking : saved.summaries_thinking,
    summaries_prompt: form.summaries_prompt,
    categorization_enabled: form.categorization_enabled,
    categorization_without_summary: form.categorization_without_summary,
    categorization_engine: form.categorization_engine,
    openrouter_categorization_model:
      form.openrouter_categorization_model === ''
        ? null
        : form.openrouter_categorization_model,
    openrouter_categorization_threshold: toNumber(form.openrouter_categorization_threshold),
    categorization_model: form.categorization_model,
    categorization_temperature: toNumber(form.categorization_temperature),
    categorization_thinking: categorizationThinking
      ? form.categorization_thinking
      : saved.categorization_thinking,
    categorization_prompt: form.categorization_prompt,
    anthropic_summaries_model: form.anthropic_summaries_model,
    anthropic_summaries_effort: form.anthropic_summaries_effort,
    anthropic_categorization_model: form.anthropic_categorization_model,
    anthropic_categorization_effort: form.anthropic_categorization_effort,
    tagging_enabled: form.tagging_enabled,
    tagging_model: form.tagging_model,
    tagging_context_length: toNumber(form.tagging_context_length),
    anthropic_tagging_model: form.anthropic_tagging_model,
    anthropic_tagging_effort: form.anthropic_tagging_effort,
    openai_summaries_model: openaiModel(
      form.openai_summaries_model,
      saved.openai_summaries_model,
    ),
    openai_summaries_effort: form.openai_summaries_effort,
    openai_categorization_model: openaiModel(
      form.openai_categorization_model,
      saved.openai_categorization_model,
    ),
    openai_categorization_effort: form.openai_categorization_effort,
    openai_tagging_model: openaiModel(form.openai_tagging_model, saved.openai_tagging_model),
    openai_tagging_effort: form.openai_tagging_effort,
  }
  const before: PreferencesPatch = {
    ...saved,
    ollama_url: saved.ollama_url ?? '',
  }
  const changed: PreferencesPatch = Object.fromEntries(
    Object.entries(current).filter(
      ([key, value]) => !Object.is(value, before[key as keyof PreferencesPatch]),
    ),
  )
  const contextLength = changedContextLength(saved, form)
  return contextLength === undefined
    ? changed
    : { ...changed, categorization_context_length: contextLength }
}

/**
 * The categorization context length to send: `null` to go back to Auto, the
 * number shown once Auto is turned off (even unedited, to keep it), or
 * `undefined` when nothing changed.
 */
function changedContextLength(saved: Preferences, form: AiSettingsForm): number | null | undefined {
  if (form.categorization_context_length_auto) {
    return saved.categorization_context_length_is_auto ? undefined : null
  }
  const typed = toNumber(form.categorization_context_length)
  return !saved.categorization_context_length_is_auto &&
    Object.is(typed, saved.categorization_context_length)
    ? undefined
    : typed
}

/** Whether `patch` has a number field that isn't one. */
export function hasInvalidNumber(patch: PreferencesPatch): boolean {
  return [
    patch.summaries_context_length,
    patch.summaries_temperature,
    patch.categorization_context_length,
    patch.categorization_temperature,
    patch.openrouter_categorization_threshold,
    patch.tagging_context_length,
  ].some((value) => Number.isNaN(value))
}

function toNumber(text: string): number {
  return text.trim() === '' ? Number.NaN : Number(text)
}

/** An empty OpenAI-compatible model field keeps the saved model, or stays unset. */
function openaiModel(text: string, saved: string | null): string | null {
  return text === '' ? saved : text
}

/**
 * The choices for "Model": every model the provider has, in its order, and
 * `selected` marked `(<missing>)` when the provider doesn't have it.
 */
export function modelOptions(
  models: string[],
  selected: string,
  missing: string,
  placeholder?: string,
): { value: string; label: string }[] {
  const offered = models.map((model) => ({ value: model, label: model }))
  if (placeholder !== undefined && selected === '') {
    return [{ value: '', label: placeholder }, ...offered]
  }
  return models.includes(selected)
    ? offered
    : [...offered, { value: selected, label: `${selected} (${missing})` }]
}
