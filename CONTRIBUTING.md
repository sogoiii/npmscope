# Contributing to npm-stats

Thank you for your interest in contributing to npm-stats! We welcome contributions from everyone.

## Development Setup

### Prerequisites
- Rust 1.70 or higher
- Git

### Getting Started

1. **Fork and clone the repository**
   ```bash
   git clone https://github.com/yourusername/npm-stats.git
   cd npm-stats
   ```

2. **Build the project**
   ```bash
   cargo build
   ```

3. **Run tests**
   ```bash
   cargo test
   ```

4. **Try it out**
   ```bash
   cargo run -- package react
   ```

## Code Standards

Before submitting a pull request, ensure your code meets these standards:

### Formatting
```bash
cargo fmt --all
```

### Linting
```bash
cargo clippy --all-targets --all-features -- -D warnings
```

### Testing
```bash
# Run all tests
cargo test --all-features

# Run tests including network-dependent integration tests
cargo test -- --ignored
```

## Pull Request Process

1. **Create a feature branch**
   ```bash
   git checkout -b feature/your-feature-name
   ```

2. **Make your changes**
   - Write clear, concise commit messages
   - Add tests for new functionality
   - Update documentation (README, code comments) as needed
   - Follow existing code style and patterns

3. **Commit your changes**
   ```bash
   git commit -m "Add feature: your feature description"
   ```

4. **Push to your fork**
   ```bash
   git push origin feature/your-feature-name
   ```

5. **Open a Pull Request**
   - Provide a clear description of the changes
   - Reference any related issues
   - Ensure all CI checks pass

## What to Contribute

### Good First Issues
Look for issues labeled `good first issue` in the issue tracker. These are beginner-friendly tasks that are a great way to get started.

### Ideas for Contributions
- Bug fixes
- New features (discuss in an issue first)
- Performance improvements
- Documentation improvements
- Test coverage improvements
- Code refactoring

## Reporting Bugs

When reporting bugs, please include:
- A clear description of the issue
- Steps to reproduce the problem
- Expected vs actual behavior
- Your environment (OS, Rust version)
- Relevant error messages or logs (use `--verbose` flag)

## Feature Requests

We love new ideas! When requesting a feature:
- Check if it's already been requested
- Explain the use case clearly
- Describe how it would work
- Consider if it aligns with the project's goals

## Code Review Process

- All submissions require review before merging
- Maintainers may request changes or clarifications
- Be patient and responsive to feedback
- Once approved, a maintainer will merge your PR

## Questions?

Feel free to open an issue for questions or reach out to the maintainers.

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
