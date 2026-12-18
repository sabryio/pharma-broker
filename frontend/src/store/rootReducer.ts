// Root Reducer
// Combines all slices into a single reducer

import { combineReducers } from '@reduxjs/toolkit'
import uiReducer from './slices/uiSlice'
import filtersReducer from './slices/filtersSlice'
import sessionReducer from './slices/sessionSlice'
import matchReviewsReducer from './slices/matchReviewsSlice'

export const rootReducer = combineReducers({
  ui: uiReducer,
  filters: filtersReducer,
  session: sessionReducer,
  matchReviews: matchReviewsReducer,
})
