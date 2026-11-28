// The "Sign in to YouTube Music" sheet's state, driven by the sign-in window's events
// (src-tauri/src/session.rs, crates/core/src/login.rs). Pure, so `signin.check.ts` can run it.

export type SignInStage = 'opening' | 'google' | 'verifying' | 'settling';

export type SignInPhase =
	| { kind: 'idle' }
	| { kind: 'waiting'; stage: SignInStage; attempt: number }
	| { kind: 'failed'; message: string };

export type SignInEvent =
	| { type: 'start' } // a sign-in button was pressed
	| { type: 'progress'; stage: Exclude<SignInStage, 'opening'>; attempt?: number }
	| { type: 'done' } // `login-done`: Ztunes itself is signed in
	| { type: 'picker' } // `account-selection-required`: the channel picker takes over
	| { type: 'cancelled' } // `login-cancelled`, or Cancel / close on the sheet
	| { type: 'error'; message: string }; // `login-error`, or the window wouldn't open

export function nextSignIn(phase: SignInPhase, event: SignInEvent): SignInPhase {
	switch (event.type) {
		case 'start':
			return { kind: 'waiting', stage: 'opening', attempt: 0 };
		case 'progress':
			return phase.kind === 'waiting'
				? { kind: 'waiting', stage: event.stage, attempt: event.attempt ?? phase.attempt }
				: phase;
		case 'error':
			return { kind: 'failed', message: event.message };
		case 'cancelled':
			// A late `login-cancelled` must not wipe an error the sheet is showing.
			return phase.kind === 'failed' ? phase : { kind: 'idle' };
		case 'done':
		case 'picker':
			return { kind: 'idle' };
	}
}
