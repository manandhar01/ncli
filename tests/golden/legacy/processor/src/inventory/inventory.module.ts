import { Module } from '@nestjs/common';
import { TypeOrmModule } from '@nestjs/typeorm';
import { BusinessModule } from '../business/business.module';
import { CommonModule } from '../common/common.module';
import { UserModule } from '../user/user.module';
import { inventoryModuleComponents } from './inventory.module.components';

const { controllers, entities, jobs, services, strategies, subscribers } =
    inventoryModuleComponents;

@Module({
    imports: [
        TypeOrmModule.forFeature(entities),
        CommonModule,
        BusinessModule,
        UserModule,
    ],
    providers: [...jobs, ...services, ...strategies, ...subscribers],
    exports: [TypeOrmModule, ...jobs, ...services],
    controllers,
})
export class InventoryModule {}
