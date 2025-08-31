-- phpMyAdmin SQL Dump
-- version 5.2.1
-- https://www.phpmyadmin.net/
--
-- Hôte : db:3306
-- Généré le : jeu. 20 fév. 2025 à 17:15
-- Version du serveur : 9.0.1
-- Version de PHP : 8.2.8

SET SQL_MODE = "NO_AUTO_VALUE_ON_ZERO";
START TRANSACTION;
SET time_zone = "+00:00";


/*!40101 SET @OLD_CHARACTER_SET_CLIENT=@@CHARACTER_SET_CLIENT */;
/*!40101 SET @OLD_CHARACTER_SET_RESULTS=@@CHARACTER_SET_RESULTS */;
/*!40101 SET @OLD_COLLATION_CONNECTION=@@COLLATION_CONNECTION */;
/*!40101 SET NAMES utf8mb4 */;

--
-- Base de données : `db`
--

-- --------------------------------------------------------

--
-- Structure de la table `addresses`
--

CREATE TABLE `addresses` (
  `id` int NOT NULL,
  `id_workspace` int DEFAULT NULL,
  `street` varchar(255) DEFAULT NULL,
  `city` varchar(100) DEFAULT NULL,
  `postal_code` varchar(20) DEFAULT NULL,
  `country` varchar(100) DEFAULT NULL,
  `latitude` float DEFAULT NULL,
  `longitude` float DEFAULT NULL,
  `created_at` timestamp NOT NULL DEFAULT (now())
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- --------------------------------------------------------

--
-- Structure de la table `bookings`
--

CREATE TABLE `bookings` (
  `id` int NOT NULL,
  `id_workspace` int DEFAULT NULL,
  `id_event` int NOT NULL,
  `firstname` varchar(255) DEFAULT NULL,
  `lastname` varchar(255) DEFAULT NULL,
  `phone` varchar(255) DEFAULT NULL,
  `email` varchar(255) DEFAULT NULL,
  `client_note` text,
  `staff_note` text,
  `uuid` varchar(36) DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- --------------------------------------------------------

--
-- Structure de la table `bookings_participants`
--

CREATE TABLE `bookings_participants` (
  `id` int NOT NULL,
  `id_booking` int DEFAULT NULL,
  `email` varchar(255) DEFAULT NULL,
  `firstname` varchar(255) DEFAULT NULL,
  `lastname` varchar(255) DEFAULT NULL,
  `age` int DEFAULT NULL,
  `weight` int DEFAULT NULL,
  `height` int DEFAULT NULL,
  `phone` varchar(255) DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;


-- --------------------------------------------------------

--
-- Structure de la table `events`
--

CREATE TABLE `events` (
  `id` int NOT NULL,
  `id_workspace` int DEFAULT NULL,
  `id_product` int NOT NULL,
  `commercial_name` varchar(255) DEFAULT NULL,
  `calendar_name` varchar(255) DEFAULT NULL,
  `desciption` text,
  `short_desciption` text,
  `max_place` int DEFAULT NULL,
  `id_appointment_address` int DEFAULT NULL,
  `id_start_address` int DEFAULT NULL,
  `dtstamp` datetime DEFAULT CURRENT_TIMESTAMP,
  `dtstart` datetime DEFAULT NULL,
  `dtend` datetime DEFAULT NULL,
  `recurrence_freq` enum('DAILY','WEEKLY','MONTHLY','YEARLY') DEFAULT NULL,
  `recurrence_interval` int DEFAULT NULL,
  `recurrence_count` int DEFAULT NULL,
  `recurrence_until` datetime DEFAULT NULL,
  `recurrence_byday` varchar(255) DEFAULT NULL,
  `recurrence_bymonthday` varchar(255) DEFAULT NULL,
  `id_recurring_parent` int DEFAULT NULL,
  `private` tinyint(1) DEFAULT '0',
  `infos_participants_before_payment` tinyint(1) DEFAULT '0'
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- --------------------------------------------------------

--
-- Structure de la table `events_users`
--

CREATE TABLE `events_users` (
  `id_event` int NOT NULL,
  `id_user` int NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- --------------------------------------------------------

--
-- Structure de la table `media`
--

CREATE TABLE `media` (
  `id` int NOT NULL,
  `id_workspace` int DEFAULT NULL,
  `filename` varchar(255) DEFAULT NULL,
  `path` varchar(255) DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;


-- --------------------------------------------------------

--
-- Structure de la table `products`
--

CREATE TABLE `products` (
  `id` int NOT NULL,
  `id_workspace` int DEFAULT NULL,
  `commercial_name` varchar(255) DEFAULT NULL,
  `calendar_name` varchar(255) DEFAULT NULL,
  `description` text,
  `short_desciption` text,
  `max_place` int DEFAULT NULL,
  `id_appointment_address` int DEFAULT NULL,
  `id_start_address` int DEFAULT NULL,
  `duration` int DEFAULT NULL,
  `reservable` tinyint(1) DEFAULT '1',
  `private` tinyint(1) DEFAULT '0',
  `infos_participants_before_payment` tinyint(1) DEFAULT '0',
  `uuid` varchar(36) DEFAULT NULL,
  `default_price` int DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- --------------------------------------------------------

--
-- Structure de la table `products_prices`
--

CREATE TABLE `products_prices` (
  `id` int NOT NULL,
  `id_product` int DEFAULT NULL,
  `name` varchar(255) DEFAULT NULL,
  `min` int DEFAULT NULL,
  `max` int DEFAULT NULL,
  `type` enum('GROUP','AGE') DEFAULT NULL,
  `price` int DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- --------------------------------------------------------

--
-- Structure de la table `product_images`
--

CREATE TABLE `product_images` (
  `id` int NOT NULL,
  `id_product` int DEFAULT NULL,
  `path` varchar(255) DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- --------------------------------------------------------


--
-- Structure de la table `user`
--

CREATE TABLE `user` (
  `id` int NOT NULL,
  `email` varchar(255) DEFAULT NULL,
  `password` varchar(255) DEFAULT NULL,
  `id_current_workspace` int DEFAULT NULL,
  `firstname` varchar(255) DEFAULT NULL,
  `lastname` varchar(255) DEFAULT NULL,
  `hex_color` varchar(7) DEFAULT NULL,
  `google_sub` varchar(255) DEFAULT NULL,
  `profile_picture_path` varchar(255) DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- --------------------------------------------------------

--
-- Structure de la table `workspaces`
--

CREATE TABLE `workspaces` (
  `id` int NOT NULL,
  `name` varchar(255) DEFAULT NULL,
  `id_owner` int DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;


-- --------------------------------------------------------

--
-- Structure de la table `workspaces_roles`
--

CREATE TABLE `workspaces_roles` (
  `id` int NOT NULL,
  `name` varchar(255) DEFAULT NULL,
  `id_workspace` int DEFAULT NULL,
  `rights` json DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- --------------------------------------------------------

--
-- Structure de la table `workspaces_users`
--

CREATE TABLE `workspaces_users` (
  `id_user` int NOT NULL,
  `id_workspace` int NOT NULL,
  `id_role` int DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

--
-- Index pour la table `addresses`
--
ALTER TABLE `addresses`
  ADD PRIMARY KEY (`id`),
  ADD KEY `addresses_id_workspace_workspaces_id_fk` (`id_workspace`);

--
-- Index pour la table `bookings`
--
ALTER TABLE `bookings`
  ADD PRIMARY KEY (`id`),
  ADD KEY `bookings_id_workspace_workspaces_id_fk` (`id_workspace`),
  ADD KEY `bookings_id_event_events_id_fk` (`id_event`);

--
-- Index pour la table `bookings_participants`
--
ALTER TABLE `bookings_participants`
  ADD PRIMARY KEY (`id`),
  ADD KEY `bookings_participants_id_booking_bookings_id_fk` (`id_booking`);

--
-- Index pour la table `events`
--
ALTER TABLE `events`
  ADD PRIMARY KEY (`id`),
  ADD KEY `events_id_workspace_workspaces_id_fk` (`id_workspace`),
  ADD KEY `events_id_product_products_id_fk` (`id_product`),
  ADD KEY `events_id_appointment_address_addresses_id_fk` (`id_appointment_address`),
  ADD KEY `events_id_start_address_addresses_id_fk` (`id_start_address`);

--
-- Index pour la table `events_users`
--
ALTER TABLE `events_users`
  ADD PRIMARY KEY (`id_user`,`id_event`),
  ADD KEY `events_users_id_event_events_id_fk` (`id_event`);

--
-- Index pour la table `media`
--
ALTER TABLE `media`
  ADD PRIMARY KEY (`id`),
  ADD KEY `media_id_workspace_workspaces_id_fk` (`id_workspace`);

--
-- Index pour la table `products`
--
ALTER TABLE `products`
  ADD PRIMARY KEY (`id`),
  ADD KEY `products_id_workspace_workspaces_id_fk` (`id_workspace`),
  ADD KEY `products_id_appointment_address_addresses_id_fk` (`id_appointment_address`),
  ADD KEY `products_id_start_address_addresses_id_fk` (`id_start_address`);

--
-- Index pour la table `products_prices`
--
ALTER TABLE `products_prices`
  ADD PRIMARY KEY (`id`),
  ADD KEY `products_prices_id_product_products_id_fk` (`id_product`);

--
-- Index pour la table `product_images`
--
ALTER TABLE `product_images`
  ADD PRIMARY KEY (`id`),
  ADD KEY `product_images_id_product_products_id_fk` (`id_product`);

--
-- Index pour la table `user`
--
ALTER TABLE `user`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `user_email_unique` (`email`),
  ADD UNIQUE KEY `user_google_sub_unique` (`google_sub`),
  ADD KEY `user_id_current_workspace_workspaces_id_fk` (`id_current_workspace`);

--
-- Index pour la table `workspaces`
--
ALTER TABLE `workspaces`
  ADD PRIMARY KEY (`id`);

--
-- Index pour la table `workspaces_roles`
--
ALTER TABLE `workspaces_roles`
  ADD PRIMARY KEY (`id`),
  ADD KEY `workspaces_roles_id_workspace_workspaces_id_fk` (`id_workspace`);

--
-- Index pour la table `workspaces_users`
--
ALTER TABLE `workspaces_users`
  ADD PRIMARY KEY (`id_user`,`id_workspace`),
  ADD KEY `workspaces_users_id_workspace_workspaces_id_fk` (`id_workspace`),
  ADD KEY `workspaces_users_id_role_workspaces_roles_id_fk` (`id_role`);

--
-- AUTO_INCREMENT pour les tables déchargées
--

--
-- AUTO_INCREMENT pour la table `addresses`
--
ALTER TABLE `addresses`
  MODIFY `id` int NOT NULL AUTO_INCREMENT;

--
-- AUTO_INCREMENT pour la table `bookings`
--
ALTER TABLE `bookings`
  MODIFY `id` int NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=53;

--
-- AUTO_INCREMENT pour la table `bookings_participants`
--
ALTER TABLE `bookings_participants`
  MODIFY `id` int NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=215;

--
-- AUTO_INCREMENT pour la table `events`
--
ALTER TABLE `events`
  MODIFY `id` int NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=63;

--
-- AUTO_INCREMENT pour la table `media`
--
ALTER TABLE `media`
  MODIFY `id` int NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=159;

--
-- AUTO_INCREMENT pour la table `products`
--
ALTER TABLE `products`
  MODIFY `id` int NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=118;

--
-- AUTO_INCREMENT pour la table `products_prices`
--
ALTER TABLE `products_prices`
  MODIFY `id` int NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=31;

--
-- AUTO_INCREMENT pour la table `product_images`
--
ALTER TABLE `product_images`
  MODIFY `id` int NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=103;

--
-- AUTO_INCREMENT pour la table `user`
--
ALTER TABLE `user`
  MODIFY `id` int NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=32;

--
-- AUTO_INCREMENT pour la table `workspaces`
--
ALTER TABLE `workspaces`
  MODIFY `id` int NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=3;

--
-- AUTO_INCREMENT pour la table `workspaces_roles`
--
ALTER TABLE `workspaces_roles`
  MODIFY `id` int NOT NULL AUTO_INCREMENT;
  
--
-- Contraintes pour les tables déchargées
--

--
-- Contraintes pour la table `addresses`
--
ALTER TABLE `addresses`
  ADD CONSTRAINT `addresses_id_workspace_workspaces_id_fk` FOREIGN KEY (`id_workspace`) REFERENCES `workspaces` (`id`);

--
-- Contraintes pour la table `bookings`
--
ALTER TABLE `bookings`
  ADD CONSTRAINT `bookings_id_event_events_id_fk` FOREIGN KEY (`id_event`) REFERENCES `events` (`id`),
  ADD CONSTRAINT `bookings_id_workspace_workspaces_id_fk` FOREIGN KEY (`id_workspace`) REFERENCES `workspaces` (`id`);

--
-- Contraintes pour la table `bookings_participants`
--
ALTER TABLE `bookings_participants`
  ADD CONSTRAINT `bookings_participants_id_booking_bookings_id_fk` FOREIGN KEY (`id_booking`) REFERENCES `bookings` (`id`);

--
-- Contraintes pour la table `events`
--
ALTER TABLE `events`
  ADD CONSTRAINT `events_id_appointment_address_addresses_id_fk` FOREIGN KEY (`id_appointment_address`) REFERENCES `addresses` (`id`),
  ADD CONSTRAINT `events_id_product_products_id_fk` FOREIGN KEY (`id_product`) REFERENCES `products` (`id`),
  ADD CONSTRAINT `events_id_start_address_addresses_id_fk` FOREIGN KEY (`id_start_address`) REFERENCES `addresses` (`id`),
  ADD CONSTRAINT `events_id_workspace_workspaces_id_fk` FOREIGN KEY (`id_workspace`) REFERENCES `workspaces` (`id`);

--
-- Contraintes pour la table `events_users`
--
ALTER TABLE `events_users`
  ADD CONSTRAINT `events_users_id_event_events_id_fk` FOREIGN KEY (`id_event`) REFERENCES `events` (`id`),
  ADD CONSTRAINT `events_users_id_user_user_id_fk` FOREIGN KEY (`id_user`) REFERENCES `user` (`id`);

--
-- Contraintes pour la table `media`
--
ALTER TABLE `media`
  ADD CONSTRAINT `media_id_workspace_workspaces_id_fk` FOREIGN KEY (`id_workspace`) REFERENCES `workspaces` (`id`);

--
-- Contraintes pour la table `products`
--
ALTER TABLE `products`
  ADD CONSTRAINT `products_id_appointment_address_addresses_id_fk` FOREIGN KEY (`id_appointment_address`) REFERENCES `addresses` (`id`),
  ADD CONSTRAINT `products_id_start_address_addresses_id_fk` FOREIGN KEY (`id_start_address`) REFERENCES `addresses` (`id`),
  ADD CONSTRAINT `products_id_workspace_workspaces_id_fk` FOREIGN KEY (`id_workspace`) REFERENCES `workspaces` (`id`);

--
-- Contraintes pour la table `products_prices`
--
ALTER TABLE `products_prices`
  ADD CONSTRAINT `products_prices_id_product_products_id_fk` FOREIGN KEY (`id_product`) REFERENCES `products` (`id`);

--
-- Contraintes pour la table `product_images`
--
ALTER TABLE `product_images`
  ADD CONSTRAINT `product_images_id_product_products_id_fk` FOREIGN KEY (`id_product`) REFERENCES `products` (`id`);

--
-- Contraintes pour la table `user`
--
ALTER TABLE `user`
  ADD CONSTRAINT `user_id_current_workspace_workspaces_id_fk` FOREIGN KEY (`id_current_workspace`) REFERENCES `workspaces` (`id`);

--
-- Contraintes pour la table `workspaces_roles`
--
ALTER TABLE `workspaces_roles`
  ADD CONSTRAINT `workspaces_roles_id_workspace_workspaces_id_fk` FOREIGN KEY (`id_workspace`) REFERENCES `workspaces` (`id`);

--
-- Contraintes pour la table `workspaces_users`
--
ALTER TABLE `workspaces_users`
  ADD CONSTRAINT `workspaces_users_id_role_workspaces_roles_id_fk` FOREIGN KEY (`id_role`) REFERENCES `workspaces_roles` (`id`),
  ADD CONSTRAINT `workspaces_users_id_user_user_id_fk` FOREIGN KEY (`id_user`) REFERENCES `user` (`id`),
  ADD CONSTRAINT `workspaces_users_id_workspace_workspaces_id_fk` FOREIGN KEY (`id_workspace`) REFERENCES `workspaces` (`id`);
COMMIT;

/*!40101 SET CHARACTER_SET_CLIENT=@OLD_CHARACTER_SET_CLIENT */;
/*!40101 SET CHARACTER_SET_RESULTS=@OLD_CHARACTER_SET_RESULTS */;
/*!40101 SET COLLATION_CONNECTION=@OLD_COLLATION_CONNECTION */;
