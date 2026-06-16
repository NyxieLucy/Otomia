# Otomia - AI Adventure Game

A CLI-based adventure game powered by AI, where you make decisions that shape your journey. Your character stats and name are revealed as you progress through the story.

## Features

- **Random Character Generation**: Each playthrough generates a unique character with random stats
- **TOML Configuration**: Game data (intro, choices, characters) stored in TOML files
- **CLI Interface**: Simple command-line interface for playing the game
- **Decision Making**: Choose from multiple paths that affect your story

## Installation

1. Clone the repository
2. Run `cargo build` to compile the project
3. Run `cargo run` to start the game

## Game Structure

The game is configured using a `game.toml` file with the following structure:

- **intro**: The opening narrative
- **characters**: Three pre-defined character templates (Aria the Rogue, Thorn the Barbarian, Eldric the Wizard)
- **choices**: Four possible paths the player can take
- **ending**: The conclusion of the journey

## How to Play

1. Run the game: `cargo run`
2. Watch as your character is randomly selected and their stats revealed
3. Choose from the available options (1-4)
4. Read the outcome and continue your adventure

## Configuration

Edit `game.toml` to customize:
- Add or modify character templates
- Change the intro and ending messages
- Add new choices or modify existing ones

## Technical Details

This project uses:
- **Rust** as the programming language
- **TOML** for configuration management
- **Serde** for TOML parsing
- **Rand** for random character generation
- **Clap** for CLI argument parsing

## Example Output

```
=== Otomia - AI Adventure Game ===

Welcome, brave adventurer! Your journey begins in the mystical land of Otomia...

=== Your Character ===
Name: Thorn
Class: Barbarian
Health: 95/100
Mana: 30/100
Strength: 95/100
Dexterity: 75/100
Intelligence: 40/100
Charisma: 65/100

=== Your Journey Begins ===
1: Enter the dark forest and search for ancient ruins
2: Seek shelter in the nearby village
3: Climb the mountain peak at dawn
4: Investigate the strange lights in the distance

After your journey, you return with legendary tales of courage and wisdom...
```
