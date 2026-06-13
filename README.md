# EcoPoint

## Project Title

EcoPoint

---

## Project Description

EcoPoint is a decentralized reward-tracking platform built on Soroban smart contracts on the Stellar blockchain. The platform records environmentally friendly actions and rewards users with transparent on-chain points.

Users can submit green activities such as bringing reusable cups, reducing plastic usage, participating in environmental campaigns, or other sustainability initiatives. Each action is recorded on-chain, creating a verifiable and transparent reward history.

The platform demonstrates how blockchain technology can be applied beyond finance to support sustainability, community engagement, and environmental responsibility.

---

## Project Vision

The vision of EcoPoint is to encourage sustainable behavior through a transparent and verifiable reward system powered by blockchain technology.

Traditional reward programs are often centralized and difficult to audit. EcoPoint aims to provide an open and trustworthy platform where environmental contributions can be recorded, tracked, and rewarded without relying on a centralized authority.

By leveraging the Stellar blockchain, EcoPoint promotes accountability, transparency, and long-term engagement in green initiatives.

---

## Key Features

### Green Action Recording

Users can record environmentally friendly actions directly through the smart contract.

Examples include:

* Bringing reusable cups
* Refusing plastic straws
* Participating in recycling programs
* Joining environmental events
* Supporting sustainability campaigns

### Point Reward System

Each recorded action grants points to the user.

Points are permanently stored on-chain and can be used to measure environmental contribution.

### User Activity Tracking

The platform tracks:

* Total user points
* Number of completed green actions
* Latest recorded activity

### Achievement Levels

Users receive achievement levels based on accumulated points.

Example levels:

* New User
* Eco Starter
* Eco Champion
* Green Hero

### Transparency and Auditability

All reward records are stored on-chain, allowing transparent verification of user participation and achievements.

### Secure Ownership

Only wallet owners can submit actions associated with their accounts through cryptographic authentication.

---

## Usage Instructions

### Deploy Contract

Deploy the EcoPoint smart contract on Stellar Testnet using Soroban Studio.

### Connect Wallet

Connect a Freighter Testnet Wallet to interact with the contract.

### Record Green Actions

Users submit environmentally friendly activities through the `record_action()` function.

Example:

```text
Bring reusable cup
Refuse plastic straw
Join campus cleanup event
```

### Earn Points

The contract automatically adds points to the user's profile.

### View Statistics

Users can retrieve:

* Current point balance
* Total action count
* Latest action
* Achievement level

### Verify On-Chain Data

The deployed Contract ID can be viewed and verified using Stellar Expert.

---

## Future Scope

### Reward Redemption System

Allow users to exchange points for:

* Vouchers
* Discounts
* Merchandise
* Event benefits

### University Sustainability Programs

Integrate EcoPoint into university activities to reward students who participate in environmental initiatives.

### Business Partnerships

Allow coffee shops, restaurants, and retail stores to reward customers for sustainable actions.

### NFT Achievement Badges

Issue blockchain-based achievement badges for milestones and accomplishments.

### Community Leaderboards

Create public rankings that showcase the most active environmental contributors.

### Mobile and Web Dashboard

Develop a complete frontend dashboard for users and administrators.

### Token Integration

Convert EcoPoints into Stellar-based tokens for expanded utility within partner ecosystems.

---

## Technology Stack

* Rust
* Soroban SDK
* Stellar Blockchain
* Stellar Testnet
* Freighter Wallet
* Soroban Studio
* Stellar Expert

---

## Smart Contract Functions

### record_action(user, action, points)

Records a green activity and awards points to the user.

### get_points(user)

Returns the user's total accumulated points.

### get_action_count(user)

Returns the total number of recorded green actions.

### get_last_action(user)

Returns the user's most recent recorded activity.

### get_total_actions()

Returns the total number of green actions stored by the contract.

### get_level(user)

Returns the achievement level based on the user's accumulated points.

---

---
## Contract Address
CAV7KDHPIER6STHW5EO3G3XWDA3Q5UNNZQPVD6HKVF5XGQQK33NDU4V2

## Contribution

Community contributions are welcome from blockchain developers, sustainability advocates, students, and organizations interested in building transparent environmental reward systems.

Fork the repository, create improvements, and submit pull requests to help expand the EcoPoint ecosystem.

---

## License

This project is licensed under the MIT License.

---

## Author

Phan Pham Dang Khoa

Built as a Stellar Soroban smart contract project for learning blockchain development and demonstrating sustainable reward systems on Stellar.
