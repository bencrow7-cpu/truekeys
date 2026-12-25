# TrueKeYs Swingers Edition RC8 (R49) — experimental door-context trial

Parent: frozen Baseline 11 / RC7 R48, commit 11d30378e6b80e31782ec754ff133c2f627b27d4.

User-reported R48 gameplay: 10 pass, 2 partial; door kick shows V when a firearm is equipped and LMB when melee-equipped or unarmed. The requested trial prefers V for melee-equipped door kicks.

The native action catalog does **not** identify a door-only action. ATTACK and SHOVE are also shared with combat. RC8 therefore experiments only in a positively identified neutral melee hand with a fresh non-hold SHOVE hint, no competing attack/trigger/throw hints and no aiming, carry, grapple, UI or throw-recovery context. In that narrow route V takes over the same native F23 light pulse used by the R48 armed LMB route; other attack keys are suppressed in that route, not globally. The action-token SHOVE/CONTEXT_X keycap follows the configured trial key. Generic ATTACK-only and button-only prompts are not treated as door evidence. If the actual door uses one of those paths or competing hints, the R48 behavior remains. An NPC SHOVE prompt could still match; this is a **trial, not a verified correction**. Reject the candidate for any inappropriate suppression or V attack. 

The only candidate INI difference is its header and appended opt-in layer. Source remains native-action only. Existing baseline configuration, all previous candidates, installer, logo, helper and production diagnostic suppression remain unchanged.

Manual tests: both VODKA and LMB, door with firearm / unarmed / melee-equipped; prompt versus actual action, repeated kicks, walk away from door while V held, regular armed/unarmed light/heavy, aiming/throw/cancel, NPC shove context near/well away from a door, F4 and Backspace recovery. No promotion before CI and manual acceptance. 
