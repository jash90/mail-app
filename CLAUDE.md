# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

> **Architecture, conventions, and SOLID rules live in `AGENTS.md` (root) and subdirectory `AGENTS.md` files.**
> This file covers only build and database gotchas and key configuration.

**Critical:** Always use `npx expo run:ios` or `bun run ios` for dev builds. `npx expo start` launches Expo Go which crashes on `RNGoogleSignin`.

**Database:** after a schema change run `bunx drizzle-kit generate`. `bunx drizzle-kit push` is for development only.

## Key Configuration

- **Lists:** Always use `@shopify/flash-list` instead of `FlatList`
- **Charts:** Use `victory-native` with `@shopify/react-native-skia` renderer
