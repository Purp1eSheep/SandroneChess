#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DemoStage {
    WaitInitialRender,
    Capture01Start,
    PlayE4,
    WaitE4AndAi,
    Capture02Encouraged,
    PlayGuaranteedBlunder,
    WaitBlunderPaused,
    Capture03DiscouragedPaused,
    ClickRetryAndPlayBest,
    WaitRetryBestAndAi,
    Capture04RetryEncouraged,
    RequestHint,
    WaitHintReady,
    Capture05Hint,
    SetupRound2MatePosition,
    PlayScholarsMate,
    WaitMateAnalyzed,
    Capture06Checkmate,
    Done,
}

impl DemoStage {
    pub(super) fn next_after_capture(self) -> Self {
        match self {
            DemoStage::Capture01Start => DemoStage::PlayE4,
            DemoStage::Capture02Encouraged => DemoStage::PlayGuaranteedBlunder,
            DemoStage::Capture03DiscouragedPaused => DemoStage::ClickRetryAndPlayBest,
            DemoStage::Capture04RetryEncouraged => DemoStage::RequestHint,
            DemoStage::Capture05Hint => DemoStage::SetupRound2MatePosition,
            DemoStage::Capture06Checkmate => DemoStage::Done,
            other => other,
        }
    }
}
