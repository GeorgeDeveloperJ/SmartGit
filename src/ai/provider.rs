pub trait AiProvider {

    fn generate_commit( &self, diff: &str ) -> Result<String, SmartGitError>;
}