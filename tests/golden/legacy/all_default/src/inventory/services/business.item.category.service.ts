import { Injectable, UnauthorizedException } from '@nestjs/common';
import { ItemCategoryEntity } from '../entities/item.category.entity';

@Injectable()
export class BusinessItemCategoryService {
    async updateActiveStatus(
        id: number,
        businessId: number,
        is_active: boolean,
    ): Promise<ItemCategoryEntity> {
        const record = await ItemCategoryEntity.first(id);
        if (record?.business_id !== businessId) throw new UnauthorizedException();

        record.is_active = is_active;
        return record.save();
    }
}
