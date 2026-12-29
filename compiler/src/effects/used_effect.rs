use crate::effects::effect::Effect;
use crate::effects::recorded_call::RecordedCall;

pub struct UsedEffect<'body> {
    pub effect: Effect,
    pub call: &'body RecordedCall,
}
